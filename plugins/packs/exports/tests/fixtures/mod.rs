//! Inputs of the tests of the `exports` plugin and the outlines that the
//! plugin must give for them. The host tests and the WebAssembly tests share
//! them.

#![allow(dead_code, reason = "each test program uses a part of the fixtures")]
#![allow(clippy::expect_used, reason = "a failed step stops the test")]

use weavon_archive::zip::ArchiveWriter;

pub(crate) use weavon_plugin_kit::testing::canonical_outline;

/// A ZIP archive with the entries `files`.
pub(crate) fn zip(files: &[(&str, &str)]) -> Vec<u8> {
    let mut writer = ArchiveWriter::new();
    for (name, data) in files {
        writer
            .write_deflated(name, data.as_bytes())
            .expect("the entry writes");
    }
    writer.finish().expect("the archive writes")
}

/// The MD5 digest of `hello` is `5d41402abc4b2a76b9719d911017c592`, and of
/// `world` is `7d793037a0760186574b0282f2f435e7` (RFC 1321).
pub(crate) const ENEX: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE en-export SYSTEM "http://xml.evernote.com/pub/evernote-export4.dtd">
<en-export export-date="20261203T120000Z" application="Evernote" version="10.0">
  <note>
    <title>Shopping</title>
    <created>20261101T090000Z</created>
    <updated>20261102T103000Z</updated>
    <tag>home</tag>
    <tag>errands</tag>
    <note-attributes>
      <author>Ana Ruiz</author>
      <source-url>https://example.com/list</source-url>
    </note-attributes>
    <content><![CDATA[<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE en-note SYSTEM "http://xml.evernote.com/pub/enml2.dtd">
<en-note><h1>List</h1><div><en-todo checked="true"/>Milk</div><div><en-todo/><b>Fresh</b> bread</div><div><en-media type="image/png" hash="5d41402abc4b2a76b9719d911017c592"/></div><div><en-media type="application/pdf" hash="7d793037a0760186574b0282f2f435e7"/></div><!-- </note> <data> --></en-note>]]></content>
    <resource>
      <data encoding="base64">aGVs
bG8=</data>
      <mime>image/png</mime>
      <resource-attributes><file-name>photo.png</file-name></resource-attributes>
    </resource>
    <resource>
      <data encoding="base64">d29ybGQ=</data>
      <mime>application/pdf</mime>
      <resource-attributes><file-name>receipt.pdf</file-name></resource-attributes>
    </resource>
  </note>
  <!-- <note>not a note</note> -->
  <note>
    <title>Second</title>
    <content><![CDATA[<en-note>Plain text</en-note>]]></content>
  </note>
</en-export>
"#;

pub(crate) const ENEX_OUTLINE: &str = "\
h1#note-1: Shopping
term: Created
: plain: 2026-11-01T09:00:00Z
term: Updated
: plain: 2026-11-02T10:30:00Z
term: Tags
: plain: home, errands
term: Author
: plain: Ana Ruiz
term: Source
: plain: [https://example.com/list](https://example.com/list)
h2: List
para: \u{2612} Milk
para: \u{2610} [b:Fresh] bread
para: ![photo.png](photo.png)
para: [receipt.pdf](receipt.pdf)
h2: Attachments
- plain: [photo.png](photo.png) (image/png, 5 bytes)
- plain: [receipt.pdf](receipt.pdf) (application/pdf, 5 bytes)
h1#note-2: Second
para: Plain text";

/// An Evernote export with one note and one resource of `bytes` decoded
/// bytes.
pub(crate) fn enex_resource(bytes: usize) -> String {
    format!(
        "<en-export><note><title>Big</title><resource><data encoding=\"base64\">{}</data>\
         <mime>application/octet-stream</mime></resource></note></en-export>",
        "AAAA\n".repeat(bytes / 3)
    )
}

/// An Evernote export with one resource whose `data` start tag has more
/// than `bytes` bytes.
pub(crate) fn enex_long_data_tag(bytes: usize) -> String {
    format!(
        "<en-export><note><title>Tag</title><resource><data encoding=\"base64\"{}>aGVsbG8=</data></resource></note></en-export>",
        " ".repeat(bytes)
    )
}

/// An Evernote export with one note of more than `bytes` bytes.
pub(crate) fn enex_long_note(bytes: usize) -> String {
    format!(
        "<en-export><note><title>Long</title><content><![CDATA[<en-note>{}</en-note>]]></content></note></en-export>",
        "x".repeat(bytes)
    )
}

pub(crate) const SLACK_USERS: &str = r#"[
  {"id": "U1", "name": "ana", "profile": {"display_name": "Ana", "real_name": "Ana Ruiz"}},
  {"id": "U2", "name": "ben", "profile": {"display_name": "Ben"}}
]"#;

pub(crate) const SLACK_CHANNELS: &str = r#"[
  {"id": "C1", "name": "general", "topic": {"value": "Weekend rides"}, "purpose": {"value": "All club talk"}}
]"#;

pub(crate) const SLACK_DMS: &str = r#"[{"id": "D1", "members": ["U1", "U2"]}]"#;

pub(crate) const SLACK_DAY_1: &str = r#"[
  {"type": "message", "user": "U1", "ts": "1793524500.000100",
   "text": "Ride at *nine* _sharp_ ~maybe~ `bring lights` <https://example.com/route|route> with <@U2> in <#C1|general> <!here> &lt;tag&gt; snake_case_name"},
  {"type": "message", "user": "U2", "ts": "1793524800.000200", "thread_ts": "1793524500.000100",
   "text": "```let x = 1;\nlet y = 2;```\n&gt; quoted line\nafter",
   "files": [{"name": "map.png", "title": "Route map", "url_private": "https://files.example.com/map.png"}]}
]"#;

pub(crate) const SLACK_DAY_2: &str = r#"[
  {"type": "other", "ts": "1793628000.000100", "text": "not shown"},
  {"type": "message", "subtype": "bot_message", "username": "weatherbot", "ts": "1793628300.000200", "text": "Rain at 15:00"}
]"#;

pub(crate) const SLACK_DM_DAY: &str =
    r#"[{"type": "message", "user": "U1", "ts": "1793527200.000300", "text": "See you"}]"#;

/// A Slack export with a channel of two days and a direct message.
pub(crate) fn slack() -> Vec<u8> {
    zip(&[
        ("channels.json", SLACK_CHANNELS),
        ("users.json", SLACK_USERS),
        ("dms.json", SLACK_DMS),
        ("general/2026-11-02.json", SLACK_DAY_2),
        ("general/2026-11-01.json", SLACK_DAY_1),
        ("general/notes.json", "[]"),
        ("D1/2026-11-01.json", SLACK_DM_DAY),
    ])
}

pub(crate) const SLACK_OUTLINE: &str = "\
h1#C1: #general
para: Weekend rides
h2: 2026-11-01
div.message[time=2026-11-01 09:15]> plain: [b:Ana] 09:15
div.message[time=2026-11-01 09:15]> para: Ride at [b:nine] [i:sharp] [s:maybe] `bring lights` [route](https://example.com/route) with @Ben in #general @here <tag> snake_case_name
div.message.reply[time=2026-11-01 09:20]> plain: [b:Ben] 09:20
div.message.reply[time=2026-11-01 09:20]> code: let x = 1;\\nlet y = 2;
div.message.reply[time=2026-11-01 09:20]> > para: quoted line
div.message.reply[time=2026-11-01 09:20]> para: after
div.message.reply[time=2026-11-01 09:20]> plain: [Route map](https://files.example.com/map.png)
h2: 2026-11-02
div.message[time=2026-11-02 14:05]> plain: [b:weatherbot] 14:05
div.message[time=2026-11-02 14:05]> para: Rain at 15:00
h1#D1: Ana, Ben
h2: 2026-11-01
div.message[time=2026-11-01 10:00]> plain: [b:Ana] 10:00
div.message[time=2026-11-01 10:00]> para: See you";

/// A Slack export with one channel and the day file `day`.
pub(crate) fn slack_day(day: &str) -> Vec<u8> {
    zip(&[
        ("channels.json", SLACK_CHANNELS),
        ("general/2026-11-01.json", day),
    ])
}

/// The text of a Slack message with each kind of markup.
pub(crate) const SLACK_MARKUP: &str = "Ride at *nine* _sharp_ ~maybe~ `bring lights` <https://example.com/route|route> with <@U2> in <#C1|general> <!here> &lt;tag&gt; snake_case_name";

/// A Slack message of the user `U9` with the text `text`. The text must
/// not need JSON escapes.
pub(crate) fn slack_message(text: &str) -> String {
    format!(r#"{{"type": "message", "user": "U9", "ts": "1793524500.000100", "text": "{text}"}}"#)
}

pub(crate) const DISCORD_MESSAGES: &str = r#"[
  {"ID": 3, "Timestamp": "2026-11-02 08:00:00", "Contents": ">>> quoted\nrest", "Attachments": ""},
  {"ID": 1, "Timestamp": "2026-11-01 09:15:00",
   "Contents": "**bold** *it* __under__ ~~gone~~ ||secret|| <@123> <#456> <:wave:789> <t:1793524500:R> plain_name `code` <not a token>",
   "Attachments": "https://cdn.example.com/a/photo.png?ex=1"}
]"#;

/// A Discord data package with one channel with messages and one without.
pub(crate) fn discord() -> Vec<u8> {
    zip(&[
        (
            "account/user.json",
            r#"{"username": "ana", "global_name": "Ana"}"#,
        ),
        (
            "messages/index.json",
            r#"{"111": "general in Cycling Club", "222": "Direct Message with ben"}"#,
        ),
        ("messages/c111/channel.json", r#"{"id": "111", "type": 0}"#),
        ("messages/c111/messages.json", DISCORD_MESSAGES),
        ("messages/c222/channel.json", r#"{"id": "222", "type": 1}"#),
    ])
}

pub(crate) const DISCORD_OUTLINE: &str = "\
h1#channel-111: general in Cycling Club
h2: 2026-11-01
div.message[time=2026-11-01 09:15]> plain: [b:Ana] 09:15
div.message[time=2026-11-01 09:15]> para: [b:bold] [i:it] [u:under] [s:gone] [span.spoiler:secret] @123 #456 :wave: 2026-11-01 09:15 UTC plain_name `code` <not a token>
div.message[time=2026-11-01 09:15]> plain: [photo.png](https://cdn.example.com/a/photo.png?ex=1)
h2: 2026-11-02
div.message[time=2026-11-02 08:00]> plain: [b:Ana] 08:00
div.message[time=2026-11-02 08:00]> > para: quoted<br>rest";

/// The text of a Discord message with each kind of markup.
pub(crate) const DISCORD_MARKUP: &str = "**bold** *it* __under__ ~~gone~~ ||secret|| <@123> <#456> <:wave:789> <t:1793524500:R> plain_name `code` <not a token>";

/// A Discord message with the text `text`. The text must not need JSON
/// escapes.
pub(crate) fn discord_message(text: &str) -> String {
    format!(r#"{{"Timestamp": "2026-11-01 09:15:00", "Contents": "{text}"}}"#)
}

/// A Discord data package with one channel with the messages file
/// `messages`.
pub(crate) fn discord_messages(messages: &str) -> Vec<u8> {
    zip(&[
        ("messages/index.json", r#"{"111": "general"}"#),
        ("messages/c111/messages.json", messages),
    ])
}

/// A JSON array of `count` copies of `item`.
pub(crate) fn json_array(item: &str, count: usize) -> String {
    format!("[{}]", vec![item; count].join(","))
}

/// A JSON value of `depth` nested arrays.
pub(crate) fn json_depth(depth: usize) -> String {
    format!("{}{}", "[".repeat(depth), "]".repeat(depth))
}
