use std::collections::HashMap;
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

pub(crate) struct IoNetState {
    pub(crate) input_stream_values: HashMap<String, InputStreamState>,
    pub(crate) byte_array_output_streams: HashMap<String, Vec<u8>>,
    pub(crate) sax_attributes: HashMap<String, Vec<(String, String)>>,
    pub(crate) server_sockets: HashMap<String, TcpListener>,
    pub(crate) sockets: HashMap<String, Arc<Mutex<TcpStream>>>,
    pub(crate) socket_output_streams: HashMap<String, Arc<Mutex<TcpStream>>>,
}

impl IoNetState {
    pub(crate) fn new() -> Self {
        Self {
            input_stream_values: HashMap::new(),
            byte_array_output_streams: HashMap::new(),
            sax_attributes: HashMap::new(),
            server_sockets: HashMap::new(),
            sockets: HashMap::new(),
            socket_output_streams: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InputStreamState {
    pub(crate) bytes: Vec<u8>,
    pub(crate) position: usize,
    pub(crate) mark: usize,
}

impl InputStreamState {
    pub(crate) fn from_bytes(bytes: Vec<u8>) -> Self {
        Self {
            bytes,
            position: 0,
            mark: 0,
        }
    }
}
