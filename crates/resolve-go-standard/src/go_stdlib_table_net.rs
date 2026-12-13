//! `GO_STDLIB_NET`: the standard-library table's rows for net, net/http, net/http/httptest and crypto/tls
//! (fork 4fdda779, go-stdlib-methods.ts:24-225, `GO_STDLIB_METHODS`).

/// `(import path, type name, methods)`, the methods written as the fork writes them: space-separated
/// `name:params/results`, in the fork's order.
pub(crate) const GO_STDLIB_NET: &[(&str, &str, &str)] = &[
    ("net", "Conn", "Close:0/1 LocalAddr:0/1 Read:1/2 RemoteAddr:0/1 SetDeadline:1/1 SetReadDeadline:1/1 \
        SetWriteDeadline:1/1 Write:1/2"),
    ("net", "PacketConn", "Close:0/1 LocalAddr:0/1 ReadFrom:1/3 SetDeadline:1/1 SetReadDeadline:1/1 \
        SetWriteDeadline:1/1 WriteTo:2/2"),
    ("net", "Listener", "Accept:0/2 Addr:0/1 Close:0/1"),
    ("net", "Addr", "Network:0/1 String:0/1"),
    ("net", "Error", "Error:0/1 Temporary:0/1 Timeout:0/1"),
    ("net", "TCPConn", "Close:0/1 CloseRead:0/1 CloseWrite:0/1 File:0/2 LocalAddr:0/1 MultipathTCP:0/2 Read:1/2 \
        ReadFrom:1/2 RemoteAddr:0/1 SetDeadline:1/1 SetKeepAlive:1/1 SetKeepAliveConfig:1/1 \
        SetKeepAlivePeriod:1/1 SetLinger:1/1 SetNoDelay:1/1 SetReadBuffer:1/1 SetReadDeadline:1/1 \
        SetWriteBuffer:1/1 SetWriteDeadline:1/1 SyscallConn:0/2 Write:1/2 WriteTo:1/2"),
    ("net", "UDPConn", "Close:0/1 File:0/2 LocalAddr:0/1 Read:1/2 ReadFrom:1/3 ReadFromUDP:1/3 \
        ReadFromUDPAddrPort:1/3 ReadMsgUDP:2/5 ReadMsgUDPAddrPort:2/5 RemoteAddr:0/1 SetDeadline:1/1 \
        SetReadBuffer:1/1 SetReadDeadline:1/1 SetWriteBuffer:1/1 SetWriteDeadline:1/1 SyscallConn:0/2 Write:1/2 \
        WriteMsgUDP:3/3 WriteMsgUDPAddrPort:3/3 WriteTo:2/2 WriteToUDP:2/2 WriteToUDPAddrPort:2/2"),
    ("net", "UnixConn", "Close:0/1 CloseRead:0/1 CloseWrite:0/1 File:0/2 LocalAddr:0/1 Read:1/2 ReadFrom:1/3 \
        ReadFromUnix:1/3 ReadMsgUnix:2/5 RemoteAddr:0/1 SetDeadline:1/1 SetReadBuffer:1/1 SetReadDeadline:1/1 \
        SetWriteBuffer:1/1 SetWriteDeadline:1/1 SyscallConn:0/2 Write:1/2 WriteMsgUnix:3/3 WriteTo:2/2 \
        WriteToUnix:2/2"),
    ("net", "TCPListener", "Accept:0/2 AcceptTCP:0/2 Addr:0/1 Close:0/1 File:0/2 SetDeadline:1/1 SyscallConn:0/2"),
    ("net", "UnixListener", "Accept:0/2 AcceptUnix:0/2 Addr:0/1 Close:0/1 File:0/2 SetDeadline:1/1 \
        SetUnlinkOnClose:1/0 SyscallConn:0/2"),
    ("net/http", "ResponseWriter", "Header:0/1 Write:1/2 WriteHeader:1/0"),
    ("net/http", "Hijacker", "Hijack:0/3"),
    ("net/http", "Flusher", "Flush:0/0"),
    ("net/http", "CloseNotifier", "CloseNotify:0/1"),
    ("net/http", "Pusher", "Push:2/1"),
    ("net/http", "Handler", "ServeHTTP:2/0"),
    ("net/http", "RoundTripper", "RoundTrip:1/2"),
    ("net/http", "File", "Close:0/1 Read:1/2 Readdir:1/2 Seek:2/2 Stat:0/2"),
    ("net/http", "FileSystem", "Open:1/2"),
    ("net/http", "CookieJar", "Cookies:1/1 SetCookies:2/0"),
    ("net/http", "ServeMux", "Handle:2/0 HandleFunc:2/0 Handler:1/2 ServeHTTP:2/0"),
    ("net/http", "Transport", "CancelRequest:1/0 Clone:0/1 CloseIdleConnections:0/0 NewClientConn:3/2 \
        RegisterProtocol:2/0 RoundTrip:1/2"),
    ("net/http/httptest", "ResponseRecorder", "Flush:0/0 Header:0/1 Result:0/1 Write:1/2 WriteHeader:1/0 \
        WriteString:1/2"),
    ("crypto/tls", "Conn", "Close:0/1 CloseWrite:0/1 ConnectionState:0/1 Handshake:0/1 HandshakeContext:1/1 \
        LocalAddr:0/1 NetConn:0/1 OCSPResponse:0/1 Read:1/2 RemoteAddr:0/1 SetDeadline:1/1 SetReadDeadline:1/1 \
        SetWriteDeadline:1/1 VerifyHostname:1/1 Write:1/2"),
];
