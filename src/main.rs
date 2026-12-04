use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::collections::HashMap;

use crate::Evenement::Message;
use crate::Evenement::Abonnement;
use crate::Evenement::SubOffert;
use crate::Evenement::Raid;
use crate::Evenement::MessageSupprime;
use crate::Evenement::Exclusion;
use crate::Evenement::ChatEfface;

/// Un évènement du chat
enum Evenement {
    Message {
        pseudo: String,
        couleur: Option<(u8, u8, u8)>,
        texte: String,
        action: bool,
    },
    Abonnement { pseudo : String, mois: u32 },
    SubOffert {donateur : String, receveur : String },
    Raid { pseudo: String, viewers: u32 },
    MessageSupprime { pseudo : String, texte: String },
    Exclusion { pseudo : String, duree: Option<u32> },
    ChatEfface,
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

/// On récupère la valeur numérique d'un tag
fn nombre(tags: &HashMap<&str, &str>, cle: &str) -> Option<u32> {
    tags.get(cle)?.parse().ok()
}


/// Le pseudo à afficher : 'display-name', sinon 'login', sinon 'defaut'
fn nom(tags: &HashMap<&str, &str>, defaut: &str) -> String {
    let nom = tags.get("display-name").filter(|n| !n.is_empty()).or(tags.get("login"));
    nom.copied().unwrap_or(defaut).to_string()
}

// exemple de ligne à découper "@color=#FF8964;display-name=Moustik :moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :salut"
fn parser(ligne: &str) -> Option<Evenement> {
    
    let (tags, reste) = ligne.strip_prefix('@')?.split_once(' ')?; // tags = "color=#FF8964;display-name=Moustik reste" = ":moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :salut"
    let (prefixe, reste) = reste.strip_prefix(':')?.split_once(' ')?; // prefixe = "moustik!moustik@moustik.tmi.twitch.tv" reste = "PRIVMSG #dantekfr :salut"
    let (commande, reste) = reste.split_once(' ')?; // commande = "PRIVMSG" reste = "#dantekfr :salut"
    let texte = reste.split_once(" :").map(|(_canal, texte)| texte); // texte = salut

    let tags = lire_tags(tags);
    let login = prefixe.split('!').next()?;

    match commande {
        "PRIVMSG" => {
            let texte = texte?; // texte peut être absent.
            let (texte, action) = match texte.strip_prefix("\x01ACTION ") {
                Some(geste) => (geste.trim_end_matches('\x01'), true),
                None => (texte, false),
            };

            Some(Message {
                pseudo: nom(&tags, login),
                couleur: tags.get("color").and_then(|c| couleur_hex(c)),
                texte: texte.to_string(),
                action,
            })
        },
        "USERNOTICE" => match *tags.get("msg-id")? {
            // ex. : @display-name=Kiwi;login=kiwi;msg-id=resub;msg-param-cumulative-months=12;system-msg=Kiwi\ssubscribed... :tmi.twitch.tv USERNOTICE #dantekfr :12 mois déjà !
            "sub" | "resub" => Some(Abonnement {
                pseudo: nom(&tags, "?"),
                mois: nombre(&tags, "msg-param-cumulative-months").unwrap_or(1),
            }),

            // ex. : @display-name=Moustik;login=moustik;msg-id=subgift;msg-param-recipient-display-name=Pomme;msg-param-months=1 :tmi.twitch.tv USERNOTICE #dantekfr
            "subgift" => Some(SubOffert {
                donateur: nom(&tags, "Anonyme"),
                receveur: tags.get("msg-param-recipient-display-name")?.to_string(),
            }),

            // ex. : @display-name=Squeezie;login=squeezie;msg-id=raid;msg-param-displayName=Squeezie;msg-param-login=squeezie;msg-param-viewerCount=1500 :tmi.twitch.tv USERNOTICE #dantekfr
            "raid" => Some(Raid {
                pseudo: tags.get("msg-param-displayName")?.to_string(),
                viewers: nombre(&tags, "msg-param-viewerCount")?,
            }),

            _ => None,
        },

        // ex. : @login=kiwi;target-msg-id=abc-123 :tmi.twitch.tv CLEARMSG #dantekfr :message supprimé
        "CLEARMSG" => Some(MessageSupprime {
            pseudo: tags.get("login")?.to_string(),
            texte: texte?.to_string(),
        }),

        // ex. : @ban-duration=600 :tmi.twitch.tv CLEARCHAT #dantekfr :kiwi   (sans " :kiwi" = chat effacé)
        "CLEARCHAT" => match texte {
            Some(pseudo) => Some(Exclusion {
                pseudo: pseudo.to_string(),
                duree: nombre(&tags, "ban-duration")
            }),

            None => Some(ChatEfface),
        },

        _ => None,
    }

   
}
fn main() -> io::Result<()> {
    let chaine = std::env::args().nth(1).unwrap_or(String::from("dantekfr")); // si un argument est donné, on récupère la chaine, sinon par défaut dantekfr.
    
    let mut flux = TcpStream::connect("irc.chat.twitch.tv:6667")?;
    
    write!(flux, "CAP REQ :twitch.tv/tags twitch.tv/commands\r\nPASS SCHMOOPIIE\r\nNICK justinfan12345\r\nJOIN #{chaine}\r\n")?; // on récupère les informations de twitch.tv (ex : /tags, /commands, etc...)
    
    let lecteur = BufReader::new(flux.try_clone()?);
    
    for ligne in lecteur.lines() {
        let ligne = ligne?;
        
        // Sans PONG, Twitch nous coupe
        if let Some(reste) = ligne.strip_prefix("PING") {
            write!(flux, "PONG{reste}\r\n")?;
            continue;
        }
        
        let Some(evenement) = parser(&ligne) else {continue};
        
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
            Abonnement { pseudo, mois: 1 } => println!("{pseudo} s'abonne !"),
            Abonnement { pseudo, mois } => println!("{pseudo} s'abonne ! Cela fait {mois} d'abonnement !"),
            SubOffert { donateur, receveur } => println!("{donateur} offre un abonnement à {receveur}"),
            Raid { pseudo, viewers } => println!("{pseudo} raid la chaine avec {viewers} viewers !"),
            MessageSupprime { pseudo, texte } => println!("Message de {pseudo} supprimé : {texte}"),
            Exclusion { pseudo, duree: Some(secondes) } => println!("{pseudo} est banni pour {secondes} s"),
            Exclusion { pseudo, duree: None } => println!("{pseudo} est banni définitivement."),
            ChatEfface => println!("le chat a été effacé"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_un_message() {
        let Some(Message { pseudo, couleur, texte, action: _ }) = parser("@color=#FF8964;display-name=Moustik :moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :salut le chat")
        else { panic!("ce n'est pas un message !"); };
        
        assert_eq!(pseudo, "Moustik");
        assert_eq!(couleur, Some((255, 137, 100)));
        assert_eq!(texte, "salut le chat");
    }

    #[test]
    fn lit_un_me() {
        let Some(Message { pseudo: _, couleur: _, texte, action}) = parser("@display-name=Moustik :moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :\x01ACTION danse\x01")
        else { panic!("ce n'est pas une commande !"); };
    
        assert_eq!(texte, "danse");
        assert!(action); // assert! = vérifie que c'est true
    }

    #[test]
    fn lit_un_raid() {
        let Some(Raid { pseudo, viewers }) = parser("@display-name=Squeezie;msg-id=raid;msg-param-displayName=Squeezie;msg-param-viewerCount=1500 :tmi.twitch.tv USERNOTICE #dantekfr") else {
            panic!("ce n'est pas un raid !");
        };

        assert_eq!(pseudo, "Squeezie");
        assert_eq!(viewers, 1500);
    }

    #[test]
    fn lit_une_exclusion() {
        let Some(Exclusion { pseudo, duree }) = parser("@ban-duration=600 :tmi.twitch.tv CLEARCHAT #dantekfr :kiwi") else {
            panic!("ce n'est pas une exclusion !");
        };

        assert_eq!(pseudo, "kiwi");
        assert_eq!(duree, Some(600));
    }

    #[test]
    fn lit_un_chat_efface() {
        assert!(matches!(parser("@room-id=1 :tmi.twitch.tv CLEARCHAT #dantekfr"), Some(ChatEfface)));
    }
}