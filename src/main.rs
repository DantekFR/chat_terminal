use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

mod irc;

mod event;

use event::Event;
use event::Event::Message;


fn main() -> io::Result<()> {
    let channel = std::env::args().nth(1).unwrap_or(String::from("dantekfr")); // si un argument est donné, on récupère la chaine, sinon par défaut dantekfr.
    
    let mut flux = TcpStream::connect("irc.chat.twitch.tv:6667")?;
    
    write!(flux, "CAP REQ :twitch.tv/tags twitch.tv/commands\r\nPASS SCHMOOPIIE\r\nNICK justinfan12345\r\nJOIN #{channel}\r\n")?; // on récupère les informations de twitch.tv (ex : /tags, /commands, etc...)
    
    let reader = BufReader::new(flux.try_clone()?);

    for line in reader.lines() {
        let line = line?;
        
        // Sans PONG, Twitch nous coupe
        if let Some(remain) = line.strip_prefix("PING") {
            write!(flux, "PONG{remain}\r\n")?;
            continue;
        }
        
        if let Ok(event) = line.parse::<Event>() {
            if event.is_a_bot() {continue; }
            println!("{event}");
        }
    }
    Ok(())
}
