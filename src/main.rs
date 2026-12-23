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
use serde_json::{Value, json};
fn run(a: &[String]) -> Result<()> {
    route(&Connection::open("synapse.sqlite")?, a)
}
fn route(c: &Connection, a: &[String]) -> Result<()> {
    c.execute_batch("CREATE TABLE IF NOT EXISTS mail(id INTEGER PRIMARY KEY AUTOINCREMENT,sender TEXT,dest TEXT,body TEXT);CREATE INDEX IF NOT EXISTS inbox ON mail(dest,id)")?;
    match (a[0].as_str(), a.len()) {
        ("send", 4) => {
            ensure!(a[3].len() <= 65536, "64 KiB limit");
            let v: Value = serde_json::from_str(&a[3])?;
            ensure!(v.is_object(), "expected JSON object");
            c.execute(
                "INSERT INTO mail(sender,dest,body) VALUES(?,?,?)",
                params![a[1], a[2], v.to_string()],
            )?;
            println!("{}", c.last_insert_rowid())
        }
        ("read", 2) => {
            let mut stmt =
                c.prepare("SELECT id,sender,body FROM mail WHERE dest=? ORDER BY id LIMIT 50")?;
            let mut rows = stmt.query([&a[1]])?;
            while let Some(r) = rows.next()? {
                println!(
                    "{}",
                    json!({"id":r.get::<_,i64>(0)?,"from":r.get::<_,String>(1)?,"payload":serde_json::from_str::<Value>(&r.get::<_,String>(2)?)?})
                )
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
