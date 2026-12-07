mod tcp;
mod tcp_multi;
mod udp;

fn main() {
    tcp::run();
    tcp_multi::run();
    udp::run();
}
