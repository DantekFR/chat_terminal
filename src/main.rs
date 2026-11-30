use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

struct Message {
    pseudo: String,
    texte: String,
}

fn parser(ligne: &str) -> Option<Message> {
    
    let (prefixe, reste) = ligne.strip_prefix(':')?.split_once(' ')?;
    let (commande, reste) = reste.split_once(' ')?;

    if commande != "PRIVMSG" {

        return None;

    }

    let (_canal, texte) = reste.split_once(" :")?;
    let pseudo = prefixe.split("!").next()?;

    Some(Message { pseudo: pseudo.to_string(), texte: texte.to_string() })
}
fn main() -> io::Result<()> {
    let chaine = std::env::args().nth(1).unwrap_or(String::from("dantekfr"));
    let mut flux = TcpStream::connect("irc.chat.twitch.tv:6667")?;
    
    write!(flux, "PASS SCHMOOPIIE\r\nNICK justinfan12345\r\nJOIN #{chaine}\r\n")?;
    
    let lecteur = BufReader::new(flux.try_clone()?);
    
    for ligne in lecteur.lines() {
        let ligne = ligne?;
        
        if let Some(reste) = ligne.strip_prefix("PING") {
            write!(flux, "PONG{reste}\r\n")?;
            continue;
        }

        if let Some(m) = parser(&ligne) {
            println!("{} : {}", m.pseudo, m.texte);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_un_message() {
        let m = parser(":moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :salut le chat").unwrap();
        
        assert_eq!(m.pseudo, "moustik");
        assert_eq!(m.texte, "salut le chat");
    }
}