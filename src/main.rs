use std::{
    env,
    net::UdpSocket,
    time::{Duration, Instant},
};

struct Args {
    address: String,
    command: String,
    timeout: Duration,
}

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() < 3 {
        eprintln!(
            "Usage: {} <host:port> <command> [timeout in seconds = 3]",
            args[0]
        );
        std::process::exit(1);
    }

    let arguments = Args {
        address: args[1].clone(),
        command: args[2].clone(),
        timeout: args
            .get(3)
            .and_then(|s| s.parse::<u64>().ok())
            .map(Duration::from_secs)
            .unwrap_or(Duration::from_secs(3)),
    };

    let is_getservers = arguments.command.starts_with("getservers");

    let socket = UdpSocket::bind("0.0.0.0:0").expect("Failed to bind socket");
    socket
        .set_read_timeout(Some(Duration::from_millis(300)))
        .expect("Failed to set socket timeout");

    let mut packet = vec![0xFF, 0xFF, 0xFF, 0xFF];
    packet.extend_from_slice(arguments.command.as_bytes());
    packet.push(b'\n');

    socket
        .send_to(&packet, &arguments.address)
        .expect("Failed to send");

    let mut responses: Vec<u8> = Vec::new();
    let mut buf = [0u8; 65535];
    let mut last_packet_time = Instant::now();
    let start_time = Instant::now();

    loop {
        match socket.recv_from(&mut buf) {
            Ok((size, _)) => {
                responses.extend_from_slice(&buf[..size]);
                last_packet_time = Instant::now();

                if !is_getservers {
                    break;
                }
            }
            Err(ref e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                if is_getservers {
                    if last_packet_time.elapsed() >= arguments.timeout {
                        break;
                    }
                    continue;
                } else {
                    if start_time.elapsed() >= arguments.timeout {
                        break;
                    }
                    continue;
                }
            }
            Err(e) => {
                eprintln!("Network error: {}", e);
                break;
            }
        }
    }

    if responses.len() >= 24
        && responses[..4] == [0xFF, 0xFF, 0xFF, 0xFF]
        && responses[4..].starts_with(b"getserversResponse")
    {
        parse_getservers_response(&responses);
    } else if responses.len() >= 5 && responses[..4] == [0xFF, 0xFF, 0xFF, 0xFF] {
        parse_single_response(&responses);
    } else {
        eprintln!("Error: Invalid or empty response");
        std::process::exit(1);
    }
}

fn parse_getservers_response(buf: &[u8]) {
    let mut i = 24;
    while i + 6 <= buf.len() {
        let segment = &buf[i..i + 6];

        if segment[0] == b'E' && segment[1] == b'O' && segment[2] == b'T' {
            break;
        }

        let ip = format!(
            "{}.{}.{}.{}",
            segment[0], segment[1], segment[2], segment[3]
        );
        let port = ((segment[4] as u16) << 8) | (segment[5] as u16);
        if port != 0 {
            println!("{ip}:{port}");
        }

        // ignore byte 7 as its a delimiter
        i += 7;
    }
}

fn parse_single_response(buf: &[u8]) {
    if let Some(pos) = buf[4..].iter().position(|&b| b == b'\n') {
        println!("Command: {}", String::from_utf8_lossy(&buf[4..4 + pos]));
        if pos + 5 < buf.len() {
            println!("{}", String::from_utf8_lossy(&buf[5 + pos..]));
        }
    }
}
