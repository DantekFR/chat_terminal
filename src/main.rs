use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

mod irc;

mod evenement;
use evenement::Evenement;
use evenement::Evenement::Message;

mod stats;
use stats::Stats;

fn main() -> io::Result<()> {
    let chaine = std::env::args().nth(1).unwrap_or(String::from("dantekfr")); // si un argument est donné, on récupère la chaine, sinon par défaut dantekfr.
    
    let mut flux = TcpStream::connect("irc.chat.twitch.tv:6667")?;
    
    write!(flux, "CAP REQ :twitch.tv/tags twitch.tv/commands\r\nPASS SCHMOOPIIE\r\nNICK justinfan12345\r\nJOIN #{chaine}\r\n")?; // on récupère les informations de twitch.tv (ex : /tags, /commands, etc...)
    
    let lecteur = BufReader::new(flux.try_clone()?);
    
    let mut stats = Stats::nouvelles();

    for ligne in lecteur.lines() {
        let ligne = ligne?;
        
        // Sans PONG, Twitch nous coupe
        if let Some(reste) = ligne.strip_prefix("PING") {
            write!(flux, "PONG{reste}\r\n")?;
            continue;
        }
        
        if let Ok(evenement) = ligne.parse::<Evenement>() {
            if evenement.est_un_bot() {continue; }
            if let Message { pseudo, ..} = &evenement { stats.compter(&pseudo);}
            println!("{evenement}");
        }
    }
    Ok(())
}
