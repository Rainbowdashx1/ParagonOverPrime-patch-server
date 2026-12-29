use std::io;
use std::net::{SocketAddr, UdpSocket};

pub const DEFAULT_PORT: u16 = 27_760;

pub fn serve(bind: SocketAddr) -> io::Result<()> {
    let socket = UdpSocket::bind(bind)?;
    println!("listening mode=ping address={bind}");
    let mut buffer = [0_u8; 65_535];
    loop {
        let (count, peer) = match socket.recv_from(&mut buffer) {
            Ok(received) => received,
            Err(error) if error.kind() == io::ErrorKind::ConnectionReset => {
                eprintln!("ping UDP receive reset; continuing");
                continue;
            }
            Err(error) => return Err(error),
        };
        match socket.send_to(&buffer[..count], peer) {
            Ok(sent) if sent == count => {}
            Ok(sent) => {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    format!("partial ping UDP reply to {peer}: {sent}/{count} bytes"),
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::ConnectionReset => {
                eprintln!("ping UDP reply reset peer={peer}; continuing");
            }
            Err(error) => return Err(error),
        }
    }
}
