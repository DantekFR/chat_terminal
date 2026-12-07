use std::collections::HashMap;
use std::str::FromStr;

use crate::irc::main_irc::*;

use crate::evenement;
use evenement::Evenement;

pub fn lire_tags(tags: &str) -> HashMap<&str, &str> {
    tags.split(';').filter_map(|t| t.split_once('=')).collect()
}

pub fn couleur_hex(hex: &str) -> Option<(u8, u8, u8)> {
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
pub fn nombre(tags: &HashMap<&str, &str>, cle: &str) -> Option<u32> {
    tags.get(cle)?.parse().ok()
}


/// Le pseudo à afficher : 'display-name', sinon 'login', sinon 'defaut'
pub fn nom(tags: &HashMap<&str, &str>, defaut: &str) -> String {
    let nom = tags.get("display-name").filter(|n| !n.is_empty()).or(tags.get("login"));
    nom.copied().unwrap_or(defaut).to_string()
}

// exemple de ligne à découper "@color=#FF8964;display-name=Moustik :moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :salut"


// Cela nous permet de lire un évènement
impl FromStr for Evenement {
    type Err = ();

    fn from_str(ligne: &str) -> Result<Self, Self::Err> {
        parser(ligne).ok_or(())
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    
    fn lire(ligne: &str) -> String {
        match ligne.parse::<Evenement>() {
            Ok(evenement) => evenement.to_string(),
            Err(_) => "(ignoré)".to_string(),
        }
    }

    #[test]
    fn test_fonction() {
        assert_eq!(lire("@display-name=Moustik :moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :@display-name=moustik-tigre :moustik!moustik.tm@moustik.tmi.twitch.tv PRIVMSG #dantekfr"), "\u{1b}[1mMoustik\u{1b}[0m : @display-name=moustik-tigre :moustik!moustik.tm@moustik.tmi.twitch.tv PRIVMSG #dantekfr");
        assert_eq!(lire("@display-name=Dante :moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :\x01ACTION danse\x01"), "\u{1b}[1m\u{1b}[3m* Dante danse\u{1b}[0m");
        assert_eq!(lire("@display-name=Kiwi;login=kiwi;msg-id=resub;system-msg=Kiwi\\ssubscribed... :tmi.twitch.tv USERNOTICE #dantekfr :12 mois déjà !"), "Kiwi s'abonne !");
        assert_eq!(lire("@display-name=Kiwi;login=kiwi;msg-id=resub;msg-param-cumulative-months=12;system-msg=Kiwi\\ssubscribed... :tmi.twitch.tv USERNOTICE #dantekfr :12 mois déjà !"), "Kiwi s'abonne ! Cela fait 12 mois d'abonnement !");
        assert_eq!(lire("@display-name=Moustik;login=moustik;msg-id=subgift;msg-param-recipient-display-name=Pomme;msg-param-months=1 :tmi.twitch.tv USERNOTICE #dantekfr"), "Moustik offre un abonnement à Pomme");
        assert_eq!(lire("@display-name=Squeezie;msg-id=raid;msg-param-displayName=Squeezie;msg-param-viewerCount=1500 :tmi.twitch.tv USERNOTICE #dantekfr"), "Squeezie raid la chaine avec 1500 viewers !");
        assert_eq!(lire("@login=kiwi;target-msg-id=abc-123 :tmi.twitch.tv CLEARMSG #dantekfr :message supprimé"), "Message de kiwi supprimé : message supprimé");
        assert_eq!(lire("@ban-duration=600 :tmi.twitch.tv CLEARCHAT #dantekfr :kiwi"), "kiwi est banni pour 600 s");
        assert_eq!(lire("@room-id=1538115585;target-user-id=1532720812;tmi-sent-ts=1796640934765 :tmi.twitch.tv CLEARCHAT #dantekfr :goldmacaw_"), "goldmacaw_ est banni définitivement.");
        assert_eq!(lire("@room-id=1538115585;target-user-id=1532720812;tmi-sent-ts=1796640934765 :tmi.twitch.tv CLEARCHAT #dantekfr"), "le chat a été effacé");
    }
}