use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../README.md"));
        return Ok(());
    }
    run(&args)
}

use rusqlite::{Connection, params};
use serde_json::value::RawValue;

#[derive(serde::Serialize)]
struct Delivery<'a> {
    id: i64,
    from: &'a str,
    payload: &'a RawValue,
}

fn payload(input: &str) -> Result<&RawValue> {
    let value: &RawValue = serde_json::from_str(input)?;
    ensure!(value.get().starts_with('{'), "expected JSON object");
    Ok(value)
}
fn run(a: &[String]) -> Result<()> {
    route(&Connection::open("synapse.sqlite")?, a)
}
fn route(c: &Connection, a: &[String]) -> Result<()> {
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    let names = if a[0] == "send" { 2 } else { 1 };
    ensure!(
        a.iter()
            .skip(1)
            .take(names)
            .all(|x| !x.trim().is_empty() && x.len() <= 128 && !x.chars().any(char::is_control)),
        "invalid mailbox name"
    );
    c.execute_batch("CREATE TABLE IF NOT EXISTS mail(id INTEGER PRIMARY KEY AUTOINCREMENT,sender TEXT,dest TEXT,body TEXT);CREATE INDEX IF NOT EXISTS inbox ON mail(dest,id)")?;
    match (a[0].as_str(), a.len()) {
        ("send", 4) => {
            ensure!(a[3].len() <= 65536, "64 KiB limit");
            let v = payload(&a[3])?;
            c.execute(
                "INSERT INTO mail(sender,dest,body) VALUES(?,?,?)",
                params![a[1], a[2], v.get()],
            )?;
            println!("{}", c.last_insert_rowid())
        }
        ("read", 2) => {
            let mut stmt =
                c.prepare("SELECT id,sender,body FROM mail WHERE dest=? ORDER BY id LIMIT 50")?;
            let mut rows = stmt.query([&a[1]])?;
            while let Some(r) = rows.next()? {
                let sender: String = r.get(1)?;
                let body: String = r.get(2)?;
                // Valid JSON can only contain literal CR and LF outside strings.
                // Keep escaped newlines in strings and emit one record per line.
                let body = body.replace(['\r', '\n'], " ");
                let delivery = Delivery {
                    id: r.get(0)?,
                    from: &sender,
                    payload: payload(&body)?,
                };
                println!("{}", serde_json::to_string(&delivery)?);
            }
        }
        ("ack", 3) => ensure!(
            c.execute(
                "DELETE FROM mail WHERE dest=? AND id=?",
                params![a[1], a[2].parse::<i64>()?]
            )? == 1,
            "unknown delivery"
        ),
        _ => anyhow::bail!("see --help"),
    };
    Ok(())
}
#[test]
fn delivery() {
    let db = Connection::open_in_memory().unwrap();
    let call = |s: &str| {
        route(
            &db,
            &s.split_whitespace().map(str::to_owned).collect::<Vec<_>>(),
        )
    };
    assert!(call("send a b bad").is_err());
    call("send a b {}").unwrap();
    call("read b").unwrap();
    assert!(call("ack a 1").is_err());
    call("ack b 1").unwrap();
    assert!(call("ack b 1").is_err())
}

#[test]
fn empty_recipient() {
    let db = Connection::open_in_memory().unwrap();
    assert!(route(&db, &["read".into(), " ".into()]).is_err());
}
