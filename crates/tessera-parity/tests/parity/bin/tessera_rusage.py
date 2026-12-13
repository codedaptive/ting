# Tessera's CPU and peak memory for one done-4 cold run (bin/done-4.sh). `ccting init` asks a detached server, whose
# child builder does the cold build; both outlive init, so /usr/bin/time on the client sees none of their work. Their
# CPU and peak are read live with proc_pid_rusage, which macOS offers only as a C call (no command prints it), hence
# Python with ctypes and nothing beyond the standard library.
#
#   python3 -I bin/tessera_rusage.py measure <state-dir> <time-file> <watch-file>
#     One line, exit 0: `<user>\t<sys>\t<peak>\t-`, or `-\t-\t-\tnot measured: <why>`. User and sys are seconds with
#     two decimals: the client's (time-file, /usr/bin/time -l) plus the server's and the builder's own and reaped
#     children's. Peak is bytes: the largest of the client's peak memory footprint and the server's and the builder's
#     lifetime maximum physical footprint. The pids come from the state dir's server.pid and builder.pid; the builder
#     must be the one the watch file named first, so a restarted builder is not counted as the whole build.
#   python3 -I bin/tessera_rusage.py watch <state-dir> <out-file> <until-pid>
#     Every 0.1 s while until-pid lives, appends builder.pid's pid to out-file when it differs from the last written.
#     Exits 0 when until-pid is gone, and on SIGTERM.
#
# A usage error exits 2. The two verbs share one file because both read builder.pid through pid_in, and measure's
# restart check reads exactly what watch wrote.
import ctypes
import json
import os
import signal
import sys
import time

USAGE = ('usage: tessera_rusage.py measure <state-dir> <time-file> <watch-file>'
         ' | watch <state-dir> <out-file> <until-pid>')
RUSAGE_INFO_V4 = 4


class RusageInfoV4(ctypes.Structure):
    """struct rusage_info_v4, as the macOS SDK's sys/resource.h lays it out."""
    _fields_ = [('ri_uuid', ctypes.c_uint8 * 16)] + [(name, ctypes.c_uint64) for name in (
        'ri_user_time', 'ri_system_time', 'ri_pkg_idle_wkups', 'ri_interrupt_wkups', 'ri_pageins', 'ri_wired_size',
        'ri_resident_size', 'ri_phys_footprint', 'ri_proc_start_abstime', 'ri_proc_exit_abstime',
        'ri_child_user_time', 'ri_child_system_time', 'ri_child_pkg_idle_wkups', 'ri_child_interrupt_wkups',
        'ri_child_pageins', 'ri_child_elapsed_abstime', 'ri_diskio_bytesread', 'ri_diskio_byteswritten',
        'ri_cpu_time_qos_default', 'ri_cpu_time_qos_maintenance', 'ri_cpu_time_qos_background',
        'ri_cpu_time_qos_utility', 'ri_cpu_time_qos_legacy', 'ri_cpu_time_qos_user_initiated',
        'ri_cpu_time_qos_user_interactive', 'ri_billed_system_time', 'ri_serviced_system_time',
        'ri_logical_writes', 'ri_lifetime_max_phys_footprint', 'ri_instructions', 'ri_cycles', 'ri_billed_energy',
        'ri_serviced_energy', 'ri_interval_max_phys_footprint', 'ri_runnable_time')]


class MachTimebaseInfo(ctypes.Structure):
    _fields_ = [('numer', ctypes.c_uint32), ('denom', ctypes.c_uint32)]


class NotMeasured(Exception):
    pass


def pid_in(path):
    """The positive integer `pid` of a JSON pid file, or None when it has none."""
    try:
        with open(path, encoding='utf-8') as f:
            pid = json.load(f).get('pid')
    except (OSError, ValueError, AttributeError):
        return None
    return pid if type(pid) is int and 0 < pid <= 2147483647 else None


def rusage(libc, ns_per_tick, role, pid):
    """(user seconds, sys seconds, lifetime peak bytes) of `pid`, children it reaped included in the times."""
    info = RusageInfoV4()
    if libc.proc_pid_rusage(pid, RUSAGE_INFO_V4, ctypes.byref(info)) != 0:
        raise NotMeasured(f'proc_pid_rusage failed for the {role} (pid {pid}): {os.strerror(ctypes.get_errno())}')
    # The times are mach absolute ticks, not nanoseconds (Apple silicon ticks at 24 MHz).
    seconds = lambda ticks: ticks * ns_per_tick / 1e9
    return (seconds(info.ri_user_time + info.ri_child_user_time),
            seconds(info.ri_system_time + info.ri_child_system_time),
            info.ri_lifetime_max_phys_footprint)


def client(time_file):
    """(user, sys, peak memory footprint) from /usr/bin/time -l's output."""
    cpu = peak = None
    try:
        with open(time_file, encoding='utf-8') as f:
            lines = f.read().splitlines()
    except OSError:
        lines = []
    for line in lines:
        t = line.split()
        if len(t) == 6 and (t[1], t[3], t[5]) == ('real', 'user', 'sys'):
            cpu = (t[2], t[4])
        if peak is None and 'peak memory footprint' in line and t[0].isdigit():
            peak = int(t[0])
    try:
        return float(cpu[0]), float(cpu[1]), int(peak)
    except (TypeError, ValueError):
        raise NotMeasured(f"the client's user, sys or peak memory footprint is not in {os.path.basename(time_file)}")


def measure(state, time_file, watch_file):
    files = {role: os.path.join(state, f'{role}.pid') for role in ('server', 'builder')}
    for role, path in files.items():
        if not os.path.exists(path):
            raise NotMeasured(f'no {role}.pid in the state dir')
    pids = {role: pid_in(path) for role, path in files.items()}
    for role, pid in pids.items():
        if pid is None:
            raise NotMeasured(f'{role}.pid has no valid numeric pid')
    try:
        with open(watch_file, encoding='utf-8') as f:
            first = f.readline().strip()
    except OSError:
        first = ''
    if not first:
        raise NotMeasured('builder.pid was not seen during the run')
    if first != str(pids['builder']):
        raise NotMeasured(f'the builder restarted during the run (builder.pid named {first} first, '
                          f'{pids["builder"]} now)')
    libc = ctypes.CDLL(None, use_errno=True)
    libc.proc_pid_rusage.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_void_p]
    base = MachTimebaseInfo()
    libc.mach_timebase_info(ctypes.byref(base))
    ns_per_tick = base.numer / base.denom
    parts = [rusage(libc, ns_per_tick, role, pid) for role, pid in pids.items()]
    user, sys_, peak = client(time_file)
    return (f'{user + sum(p[0] for p in parts):.2f}\t{sys_ + sum(p[1] for p in parts):.2f}\t'
            f'{max([peak] + [p[2] for p in parts])}\t-')


def alive(pid):
    # Only ESRCH proves the pid gone; EPERM means it lives under another user.
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        pass
    return True


def watch(state, out_file, until):
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))
    path = os.path.join(state, 'builder.pid')
    last = None
    with open(out_file, 'a', encoding='utf-8') as out:
        while alive(until):
            pid = pid_in(path)
            if pid is not None and pid != last:
                out.write(f'{pid}\n')
                out.flush()
                last = pid
            time.sleep(0.1)


def main(argv):
    if len(argv) == 4 and argv[0] == 'measure':
        try:
            print(measure(*argv[1:]))
        except NotMeasured as why:
            print(f'-\t-\t-\tnot measured: {why}')
        return 0
    if len(argv) == 4 and argv[0] == 'watch' and argv[3].isdigit():
        watch(argv[1], argv[2], int(argv[3]))
        return 0
    print(USAGE, file=sys.stderr)
    return 2


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
