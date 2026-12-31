use super::HttpListener;
use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

impl HttpListener {
    pub fn connections(&self) -> Arc<Mutex<HashMap<u64, TcpStream>>> {
        self.connections.clone()
    }
}
