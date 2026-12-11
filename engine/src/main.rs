use anyhow::{Result, bail, ensure};
use iroh::EndpointId;
use std::{
    env,
    io::{self, IsTerminal, Write},
    path::PathBuf,
};
use taiga_lan::{Purpose, session::Session};

use zeroize::Zeroizing;

fn password() -> Result<Zeroizing<String>> {
    let input = if io::stdin().is_terminal() {
        rpassword::prompt_password("Kasa parolası: ")?
    } else {
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        line.truncate(line.trim_end_matches(['\r', '\n']).len());
        line
    };
    let value = Zeroizing::new(input);
    ensure!(
        value.trim().chars().count() >= 16,
        "En az 16 karakterlik parola gerekli"
    );
    Ok(value)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [file, cmd, rest @ ..] = args.as_slice() else {
        bail!("taiga-lan <kasa.tsc> init|id|list|revoke|pair-listen|pair-connect|listen|connect");
    };
    let path = env::current_dir()?.join(PathBuf::from(file));
    let pass = password()?;
    let create = cmd == "init" && rest.is_empty();
    if create && io::stdin().is_terminal() {
        eprintln!("Yeni parolayı tekrar girin.");
        ensure!(password()? == pass, "Parolalar eşleşmiyor");
    }
    let mut session = Session::open(path, pass, create)?;
    match (cmd.as_str(), rest) {
        ("init" | "id", []) => println!("{}", session.id()),
        ("list", []) => {
            for peer in session.peers() {
                println!("{peer}");
            }
        }
        ("revoke", [id]) => {
            session.revoke(id.parse()?)?;
            println!("REVOKED");
        }
        ("pair-connect" | "connect", [_, _, _]) | ("pair-listen" | "listen", [_, _]) => {
            let peer = rest[0].parse::<EndpointId>()?;
            ensure!(
                peer.to_string() == rest[0] && peer != session.id(),
                "Karşı cihazın tam kimliği gerekli"
            );
            let pairing = cmd.starts_with("pair-");
            let target = rest.get(2).map(|s| s.parse()).transpose()?;
            let purpose = if pairing {
                Purpose::Pair
            } else {
                Purpose::Ping
            };
            session
                .manual(peer, rest[1].parse()?, target, purpose, |address| {
                    println!("BOUND {address}");
                    io::stdout().flush()?;
                    Ok(())
                })
                .await?;
            if pairing {
                println!("PAIRED {peer}");
            } else {
                println!("OK {peer}");
            }
        }
        _ => bail!("Komut veya parametreler geçersiz. BUILD.md dosyasına bakın."),
    }
    Ok(())
}
