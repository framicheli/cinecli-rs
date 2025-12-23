const TRACKERS: &[&str] = &[
    "udp://open.demonii.com:1337/announce",
    "udp://tracker.openbittorrent.com:80/announce",
    "udp://tracker.coppersurfer.tk:6969/announce",
    "udp://glotorrents.pw:6969/announce",
];

pub fn build_magnet(hash: &str, name: &str) -> String {
    let dn = urlencoding::encode(name);

    let trackers = TRACKERS
        .iter()
        .map(|t| format!("&tr={}", urlencoding::encode(t)))
        .collect::<String>();

    format!("magnet:?xt=urn:btih:{hash}&dn={dn}{trackers}")
}

pub fn open_magnet(magnet_url: &str) -> Result<(), std::io::Error> {
    open::that(magnet_url)
}

pub fn download_torrent(torrent_url: &str) -> Result<(), std::io::Error> {
    open::that(torrent_url)
}
