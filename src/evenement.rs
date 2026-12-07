use std::fmt;

use crate::evenement::Evenement::Message;
use crate::evenement::Evenement::Abonnement;
use crate::evenement::Evenement::SubOffert;
use crate::evenement::Evenement::Raid;
use crate::evenement::Evenement::MessageSupprime;
use crate::evenement::Evenement::Exclusion;
use crate::evenement::Evenement::ChatEfface;

// Les bots à masquer
const BOTS: [&str; 4] = ["nightbot", "streamelements", "moobot", "dantekos_bot"];

/// Un évènement du chat
pub enum Evenement {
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

impl Evenement {
    fn pseudo(&self) -> Option<&str> {
        match self {
            Message { pseudo , ..}
            | Abonnement { pseudo, .. }
            | Raid {pseudo, ..}
            | MessageSupprime { pseudo, ..}
            | Exclusion { pseudo, ..} => Some(pseudo),
            SubOffert {donateur, ..} => Some(donateur),
            ChatEfface => None,
        }
    }
    pub fn est_un_bot(&self) -> bool {
        match self.pseudo() {
            Some(pseudo) => BOTS.iter().any(|bot| pseudo.eq_ignore_ascii_case(bot)),
            None => false,
        }
    }
}

/// On donne à Evenement la capacité Display
impl fmt::Display for Evenement { 
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Message { pseudo, couleur, texte, action} => {
                    let style = match couleur {
                        Some((r, g, b)) => format!("\x1b[1;38;2;{r};{g};{b}m"),
                        None => "\x1b[1m".to_string(),
                    };

                    if *action {
                        write!(f, "{style}\x1b[3m* {pseudo} {texte}\x1b[0m")
                    } else {
                        write!(f, "{style}{pseudo}\x1b[0m : {texte}")
                    }

                }
                Abonnement { pseudo, mois: 1 } => write!(f, "{pseudo} s'abonne !"),
                Abonnement { pseudo, mois } => write!(f, "{pseudo} s'abonne ! Cela fait {mois} mois d'abonnement !"),
                SubOffert { donateur, receveur } => write!(f, "{donateur} offre un abonnement à {receveur}"),
                Raid { pseudo, viewers } => write!(f, "{pseudo} raid la chaine avec {viewers} viewers !"),
                MessageSupprime { pseudo, texte } => write!(f, "Message de {pseudo} supprimé : {texte}"),
                Exclusion { pseudo, duree: Some(secondes) } => write!(f, "{pseudo} est banni pour {secondes} s"),
                Exclusion { pseudo, duree: None } => write!(f, "{pseudo} est banni définitivement."),
                ChatEfface => write!(f, "le chat a été effacé"),
        }
    }
}