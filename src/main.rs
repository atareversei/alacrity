use crate::settings::net::dns;

mod net;
mod settings;

fn main() {
    let settings = settings::Settings {
        net: settings::net::NetSettings {
            dns: dns::DnsSettings::new(),
        },
    };
}
