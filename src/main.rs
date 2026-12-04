use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::collections::HashMap;

use crate::Evenement::Message;

/// Un évènement du chat
enum Evenement {
    Message {
        pseudo: String,
        couleur: Option<(u8, u8, u8)>,
        texte: String,
        action: bool,
    },
}

fn lire_tags(tags: &str) -> HashMap<&str, &str> {
    tags.split(';').filter_map(|t| t.split_once('=')).collect()
}

fn couleur_hex(hex: &str) -> Option<(u8, u8, u8)> {
    let hex = hex.strip_prefix('#')?;
    
    if hex.len() != 6 {
        return None;
    }

    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;

    Some((r, g, b))
}


/// Lit une ligne brute de Twitch ; None si on ne sait pas l'afficher
fn parser(ligne: &str) -> Option<Evenement> {
    
    let (tags, reste) = ligne.strip_prefix('@')?.split_once(' ')?;
    let (prefixe, reste) = reste.strip_prefix(':')?.split_once(' ')?;
    let (commande, reste) = reste.split_once(' ')?;

    if commande != "PRIVMSG" {

        return None;

    }

    let (_canal, texte) = reste.split_once(" :")?;
    let tags = lire_tags(tags);
    let login = prefixe.split('!').next()?;
    let pseudo = tags.get("display-name").filter(|n| !n.is_empty()).copied().unwrap_or(login);

    let (texte, action) = match texte.strip_prefix("\x01ACTION ") {
        Some(geste) => (geste.trim_end_matches('\x01'), true),
        None => (texte, false),
    };

    Some(Message {
        pseudo: pseudo.to_string(),
        couleur: tags.get("color").and_then(|c| couleur_hex(c)),
        texte: texte.to_string(),
        action,
     })
}
fn main() -> io::Result<()> {
    let chaine = std::env::args().nth(1).unwrap_or(String::from("dantekfr"));
    let mut flux = TcpStream::connect("irc.chat.twitch.tv:6667")?;
    
    write!(flux, "CAP REQ :twitch.tv/tags\r\nPASS SCHMOOPIIE\r\nNICK justinfan12345\r\nJOIN #{chaine}\r\n")?;
    
    let lecteur = BufReader::new(flux.try_clone()?);
    
    for ligne in lecteur.lines() {
        let ligne = ligne?;
        
        // Sans PONG, Twitch nous coupe
        if let Some(reste) = ligne.strip_prefix("PING") {
            write!(flux, "PONG{reste}\r\n")?;
            continue;
        }

        if let Some(evenement) = parser(&ligne) {
            match evenement {
                Message { pseudo, couleur, texte, action} => {
                    let style = match couleur {
                        Some((r, g, b)) => format!("\x1b[1;38;2;{r};{g};{b}m"),
                        None => "\x1b[1m".to_string(),
                    };
                    if action {
                        println!("{style}\x1b[3m* {pseudo} {texte}\x1b[0m");
                    } else {
                        println!("{style}{pseudo}\x1b[0m : {texte}");
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_un_message() {
        let Message { pseudo, couleur, texte, action: _ } = parser("@color=#FF8964;display-name=Moustik :moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :salut le chat").unwrap();
        
        assert_eq!(pseudo, "Moustik");
        assert_eq!(couleur, Some((255, 137, 100)));
        assert_eq!(texte, "salut le chat");
    }

    #[test]
    fn lit_un_me() {
        let Message { pseudo: _, couleur: _, texte, action} = parser("@display-name=Moustik :moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :\x01ACTION danse\x01").unwrap();
    
        assert_eq!(texte, "danse");
        assert!(action); // assert! = vérifie que c'est true
    }

}