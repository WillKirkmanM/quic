use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};

/// Represents the state of a single QUIC connection.
struct Connection {
    peer_addr: SocketAddr,
    client_conn_id: Vec<u8>, // The ID the client is using for us
    server_conn_id: Vec<u8>, // The ID we are using for the client
}

impl Connection {
    /// Creates a new connection state and generates a "server" connection ID.
    pub fn new(peer_addr: SocketAddr, client_conn_id: Vec<u8>) -> Self {
        let mut server_conn_id = client_conn_id.clone();
        server_conn_id.reverse();

        println!(
            "  -> New connection created. Client DCID: {:?}, Server SCID: {:?}",
            client_conn_id, server_conn_id
        );

        Self {
            peer_addr,
            client_conn_id,
            server_conn_id,
        }
    }

    /// Creates a response packet.
    pub fn create_response_packet(&self) -> Vec<u8> {
        let header = b'S'; // 'S' for Server packet
        let payload = b"SERVER_REPLY";
        let mut packet = Vec::new();

        // The response packet includes the server's chosen connection ID.
        packet.push(header);
        packet.extend_from_slice(&self.server_conn_id);
        packet.extend_from_slice(payload);
        packet
    }
}

/// An interactive QUIC server.
pub struct QuicServer {
    socket: UdpSocket,
    connections: HashMap<Vec<u8>, Connection>,
}

impl QuicServer {
    /// Creates a new server and binds it to the given address.
    pub fn listen(addr: &str) -> Result<Self, std::io::Error> {
        let socket = UdpSocket::bind(addr)?;
        println!("🚀 Interactive QUIC server listening on {}", addr);
        Ok(QuicServer {
            socket,
            connections: HashMap::new(),
        })
    }

    /// The main event loop of the server.
    pub fn run(&mut self) {
        let mut buf = [0u8; 2048];

        loop {
            // 1. Wait for and receive a single UDP datagram.
            let (len, src_addr) = self.socket.recv_from(&mut buf).expect("Failed to receive data");
            let datagram = &buf[..len];
            println!("\nReceived {} bytes from {}", len, src_addr);

            // 2. Parsingof the header to get the Destination Connection ID.
            if datagram.len() < 9 {
                eprintln!("Packet too short, dropping.");
                continue;
            }
            let dest_conn_id = datagram[1..9].to_vec();

            // 3. Look up or create the connection.
            let connection = self
                .connections
                .entry(dest_conn_id.clone())
                .or_insert_with(|| {
                    println!("✨ New connection detected with DCID: {:?}", dest_conn_id);
                    Connection::new(src_addr, dest_conn_id)
                });

            // 4. Create a response packet.
            let response_packet = connection.create_response_packet();

            // 5. Send the response packet back to the original sender.
            self.socket
                .send_to(&response_packet, src_addr)
                .expect("Failed to send response");
                
            println!("✅ Replied to {} with a {}-byte packet.", src_addr, response_packet.len());
        }
    }
}

fn main() {
    let mut server = QuicServer::listen("127.0.0.1:4433").expect("Could not start server");
    server.run();
}