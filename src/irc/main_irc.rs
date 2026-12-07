use crate::irc::irc_modules::*;

use crate::evenement::Evenement;
use crate::evenement::Evenement::*;

pub fn parser(ligne: &str) -> Option<Evenement> {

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