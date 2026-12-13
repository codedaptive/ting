//! `GO_STDLIB_IO`: the standard-library table's rows for io, io/fs, os, bufio, bytes, strings and compress/gzip
//! (fork 4fdda779, go-stdlib-methods.ts:24-225, `GO_STDLIB_METHODS`).

/// `(import path, type name, methods)`, the methods written as the fork writes them: space-separated
/// `name:params/results`, in the fork's order.
pub(crate) const GO_STDLIB_IO: &[(&str, &str, &str)] = &[
    ("io", "Reader", "Read:1/2"),
    ("io", "Writer", "Write:1/2"),
    ("io", "Closer", "Close:0/1"),
    ("io", "Seeker", "Seek:2/2"),
    ("io", "ReadWriter", "Read:1/2 Write:1/2"),
    ("io", "ReadCloser", "Close:0/1 Read:1/2"),
    ("io", "WriteCloser", "Close:0/1 Write:1/2"),
    ("io", "ReadWriteCloser", "Close:0/1 Read:1/2 Write:1/2"),
    ("io", "ReadSeeker", "Read:1/2 Seek:2/2"),
    ("io", "ReadSeekCloser", "Close:0/1 Read:1/2 Seek:2/2"),
    ("io", "WriteSeeker", "Seek:2/2 Write:1/2"),
    ("io", "ReadWriteSeeker", "Read:1/2 Seek:2/2 Write:1/2"),
    ("io", "ReaderFrom", "ReadFrom:1/2"),
    ("io", "WriterTo", "WriteTo:1/2"),
    ("io", "ReaderAt", "ReadAt:2/2"),
    ("io", "WriterAt", "WriteAt:2/2"),
    ("io", "ByteReader", "ReadByte:0/2"),
    ("io", "ByteScanner", "ReadByte:0/2 UnreadByte:0/1"),
    ("io", "ByteWriter", "WriteByte:1/1"),
    ("io", "RuneReader", "ReadRune:0/3"),
    ("io", "RuneScanner", "ReadRune:0/3 UnreadRune:0/1"),
    ("io", "StringWriter", "WriteString:1/2"),
    ("io", "PipeReader", "Close:0/1 CloseWithError:1/1 Read:1/2"),
    ("io", "PipeWriter", "Close:0/1 CloseWithError:1/1 Write:1/2"),
    ("io", "SectionReader", "Outer:0/3 Read:1/2 ReadAt:2/2 Seek:2/2 Size:0/1"),
    ("io/fs", "FS", "Open:1/2"),
    ("io/fs", "File", "Close:0/1 Read:1/2 Stat:0/2"),
    ("io/fs", "DirEntry", "Info:0/2 IsDir:0/1 Name:0/1 Type:0/1"),
    ("io/fs", "FileInfo", "IsDir:0/1 ModTime:0/1 Mode:0/1 Name:0/1 Size:0/1 Sys:0/1"),
    ("io/fs", "ReadDirFile", "Close:0/1 Read:1/2 ReadDir:1/2 Stat:0/2"),
    ("io/fs", "ReadDirFS", "Open:1/2 ReadDir:1/2"),
    ("io/fs", "ReadFileFS", "Open:1/2 ReadFile:1/2"),
    ("io/fs", "StatFS", "Open:1/2 Stat:1/2"),
    ("io/fs", "SubFS", "Open:1/2 Sub:1/2"),
    ("io/fs", "GlobFS", "Glob:1/2 Open:1/2"),
    ("os", "File", "Chdir:0/1 Chmod:1/1 Chown:2/1 Close:0/1 Fd:0/1 Name:0/1 PollFD:0/1 Read:1/2 ReadAt:2/2 \
        ReadDir:1/2 ReadFrom:1/2 Readdir:1/2 Readdirnames:1/2 Seek:2/2 SetDeadline:1/1 SetReadDeadline:1/1 \
        SetWriteDeadline:1/1 Stat:0/2 Sync:0/1 SyscallConn:0/2 Truncate:1/1 Write:1/2 WriteAt:2/2 \
        WriteString:1/2 WriteTo:1/2"),
    ("os", "FileInfo", "IsDir:0/1 ModTime:0/1 Mode:0/1 Name:0/1 Size:0/1 Sys:0/1"),
    ("os", "DirEntry", "Info:0/2 IsDir:0/1 Name:0/1 Type:0/1"),
    ("os", "Signal", "Signal:0/0 String:0/1"),
    ("bufio", "Reader", "Buffered:0/1 Discard:1/2 Peek:1/2 Read:1/2 ReadByte:0/2 ReadBytes:1/2 ReadLine:0/3 \
        ReadRune:0/3 ReadSlice:1/2 ReadString:1/2 Reset:1/0 Size:0/1 UnreadByte:0/1 UnreadRune:0/1 WriteTo:1/2"),
    ("bufio", "Writer", "Available:0/1 AvailableBuffer:0/1 Buffered:0/1 Flush:0/1 ReadFrom:1/2 Reset:1/0 \
        Size:0/1 Write:1/2 WriteByte:1/1 WriteRune:1/2 WriteString:1/2"),
    ("bufio", "ReadWriter", "Available:0/1 AvailableBuffer:0/1 Buffered:0/1 Discard:1/2 Flush:0/1 Peek:1/2 \
        Read:1/2 ReadByte:0/2 ReadBytes:1/2 ReadFrom:1/2 ReadLine:0/3 ReadRune:0/3 ReadSlice:1/2 ReadString:1/2 \
        Reset:1/0 Size:0/1 UnreadByte:0/1 UnreadRune:0/1 Write:1/2 WriteByte:1/1 WriteRune:1/2 WriteString:1/2 \
        WriteTo:1/2"),
    ("bytes", "Buffer", "Available:0/1 AvailableBuffer:0/1 Bytes:0/1 Cap:0/1 Grow:1/0 Len:0/1 Next:1/1 Peek:1/2 \
        Read:1/2 ReadByte:0/2 ReadBytes:1/2 ReadFrom:1/2 ReadRune:0/3 ReadString:1/2 Reset:0/0 String:0/1 \
        Truncate:1/0 UnreadByte:0/1 UnreadRune:0/1 Write:1/2 WriteByte:1/1 WriteRune:1/2 WriteString:1/2 \
        WriteTo:1/2"),
    ("bytes", "Reader", "Len:0/1 Read:1/2 ReadAt:2/2 ReadByte:0/2 ReadRune:0/3 Reset:1/0 Seek:2/2 Size:0/1 \
        UnreadByte:0/1 UnreadRune:0/1 WriteTo:1/2"),
    ("strings", "Reader", "Len:0/1 Read:1/2 ReadAt:2/2 ReadByte:0/2 ReadRune:0/3 Reset:1/0 Seek:2/2 Size:0/1 \
        UnreadByte:0/1 UnreadRune:0/1 WriteTo:1/2"),
    ("strings", "Builder", "Cap:0/1 Grow:1/0 Len:0/1 Reset:0/0 String:0/1 Write:1/2 WriteByte:1/1 WriteRune:1/2 \
        WriteString:1/2"),
    ("compress/gzip", "Reader", "Close:0/1 Multistream:1/0 Read:1/2 Reset:1/1"),
    ("compress/gzip", "Writer", "Close:0/1 Flush:0/1 Reset:1/0 Write:1/2"),
];
