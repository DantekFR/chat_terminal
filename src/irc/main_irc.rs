use crate::irc::irc_modules::*;

use crate::event::Event;
use crate::event::Event::*;

pub fn parser(line: &str) -> Option<Event> {

    let (tags, remain) = line.strip_prefix('@')?.split_once(' ')?; // tags = "color=#FF8964;display-name=Moustik remain" = ":moustik!moustik@moustik.tmi.twitch.tv PRIVMSG #dantekfr :salut"
    let (prefix, remain) = remain.strip_prefix(':')?.split_once(' ')?; // prefix = "moustik!moustik@moustik.tmi.twitch.tv" remain = "PRIVMSG #dantekfr :salut"
    let (command, remain) = remain.split_once(' ')?; // command = "PRIVMSG" remain = "#dantekfr :salut"
    let text = remain.split_once(" :").map(|(_canal, text)| text); // text = salut

    let tags = read_tags(tags);
    let login = prefix.split('!').next()?;

    match command {
        "PRIVMSG" => {
            let text = text?; // texte peut être absent.
            let (text, action) = match text.strip_prefix("\x01ACTION ") {
                Some(gesture) => (gesture.trim_end_matches('\x01'), true),
                None => (text, false),
            };

            Some(Message {
                pseudo: name(&tags, login),
                color: tags.get("color").and_then(|c| color_hex(c)),
                text: text.to_string(),
                action,
            })
        },
        "USERNOTICE" => match *tags.get("msg-id")? {
            // ex. : @display-name=Kiwi;login=kiwi;msg-id=resub;msg-param-cumulative-months=12;system-msg=Kiwi\ssubscribed... :tmi.twitch.tv USERNOTICE #dantekfr :12 mois déjà !
            "sub" | "resub" => Some(Subscribe {
                pseudo: name(&tags, "?"),
                month: number(&tags, "msg-param-cumulative-months").unwrap_or(1),
            }),

            // ex. : @display-name=Moustik;login=moustik;msg-id=subgift;msg-param-recipient-display-name=Pomme;msg-param-months=1 :tmi.twitch.tv USERNOTICE #dantekfr
            "subgift" => Some(SubGift {
                sender: name(&tags, "Anonyme"),
                recipient: tags.get("msg-param-recipient-display-name")?.to_string(),
            }),

            // ex. : @display-name=Squeezie;login=squeezie;msg-id=raid;msg-param-displayName=Squeezie;msg-param-login=squeezie;msg-param-viewerCount=1500 :tmi.twitch.tv USERNOTICE #dantekfr
            "raid" => Some(Raid {
                pseudo: tags.get("msg-param-displayName")?.to_string(),
                viewers: number(&tags, "msg-param-viewerCount")?,
            }),

            _ => None,
        },

        // ex. : @login=kiwi;target-msg-id=abc-123 :tmi.twitch.tv CLEARMSG #dantekfr :message supprimé
        "CLEARMSG" => Some(ClearedMessage {
            pseudo: tags.get("login")?.to_string(),
            text: text?.to_string(),
        }),

        // ex. : @ban-duration=600 :tmi.twitch.tv CLEARCHAT #dantekfr :kiwi   (sans " :kiwi" = chat effacé)
        "CLEARCHAT" => match text {
            Some(pseudo) => Some(Ban {
                pseudo: pseudo.to_string(),
                duration: number(&tags, "ban-duration")
            }),

            None => Some(ClearedChat),
        },

        _ => None,
    }

   
}