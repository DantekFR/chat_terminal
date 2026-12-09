use std::fmt;

use crate::event::Event::Message;
use crate::event::Event::Subscribe;
use crate::event::Event::SubGift;
use crate::event::Event::Raid;
use crate::event::Event::ClearedMessage;
use crate::event::Event::Ban;
use crate::event::Event::ClearedChat;

// Les bots à masquer
const BOTS: [&str; 4] = ["nightbot", "streamelements", "moobot", "dantekos_bot"];

/// Un évènement du chat
pub enum Event {
    Message {
        pseudo: String,
        color: Option<(u8, u8, u8)>,
        text: String,
        action: bool,
    },
    Subscribe { pseudo : String, month: u32 },
    SubGift { sender: String, recipient: String },
    Raid { pseudo: String, viewers: u32 },
    ClearedMessage { pseudo : String, text: String },
    Ban { pseudo : String, duration: Option<u32> },
    ClearedChat,
}

impl Event {
    fn pseudo(&self) -> Option<&str> {
        match self {
            Message { pseudo , ..}
            | Subscribe { pseudo, .. }
            | Raid {pseudo, ..}
            | ClearedMessage { pseudo, ..}
            | Ban { pseudo, ..} => Some(pseudo),
            SubGift { sender, ..} => Some(sender),
            ClearedChat => None,
        }
    }
    pub fn is_a_bot(&self) -> bool {
        match self.pseudo() {
            Some(pseudo) => BOTS.iter().any(|bot| pseudo.eq_ignore_ascii_case(bot)),
            None => false,
        }
    }
}

/// On donne à Evenement la capacité Display
impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Message { pseudo, color, text, action} => {
                    let style = match color {
                        Some((r, g, b)) => format!("\x1b[1;38;2;{r};{g};{b}m"),
                        None => "\x1b[1m".to_string(),
                    };

                    if *action {
                        write!(f, "{style}\x1b[3m* {pseudo} {text}\x1b[0m")
                    } else {
                        write!(f, "{style}{pseudo}\x1b[0m : {text}")
                    }

                }
                Subscribe { pseudo, month: 1 } => write!(f, "{pseudo} s'abonne !"),
                Subscribe { pseudo, month } => write!(f, "{pseudo} s'abonne ! Cela fait {month} mois d'abonnement !"),
                SubGift { sender, recipient } => write!(f, "{sender} offre un abonnement à {recipient}"),
                Raid { pseudo, viewers } => write!(f, "{pseudo} raid la chaine avec {viewers} viewers !"),
                ClearedMessage { pseudo, text } => write!(f, "Message de {pseudo} supprimé : {text}"),
                Ban { pseudo, duration: Some(secondes) } => write!(f, "{pseudo} est banni pour {secondes} s"),
                Ban { pseudo, duration: None } => write!(f, "{pseudo} est banni définitivement."),
                ClearedChat => write!(f, "le chat a été effacé"),
        }
    }
}