mod vault;

use anyhow::{Context, Result, bail, ensure};
use iroh::EndpointId;
use std::{
    env,
    fs::OpenOptions,
    io::{self, IsTerminal, Write},
    path::PathBuf,
};
use taiga_lan::{Lan, Purpose};
use vault::Vault;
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
    ensure!(
        path.extension().is_some_and(|s| s == "tsc"),
        "Kasa uzantısı .tsc olmalı"
    );
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("tsc.lock"))?;
    lock.try_lock().context("Kasa kullanımda")?;
    let pass = password()?;
    if cmd == "init" && rest.is_empty() {
        ensure!(!path.try_exists()?, "Mevcut kasa değiştirilemez");
        if io::stdin().is_terminal() {
            eprintln!("Yeni parolayı tekrar girin.");
            ensure!(password()? == pass, "Parolalar eşleşmiyor");
        }
        let vault = Vault::create();
        vault.save(&path, &pass, true)?;
        println!("{}", vault.key.public());
        return Ok(());
    }
    let mut vault = Vault::load(&path, &pass).context("Kasa açılamadı")?;
    match (cmd.as_str(), rest) {
        ("id", []) => println!("{}", vault.key.public()),
        ("list", []) => {
            for peer in vault.peers {
                println!("{peer}");
            }
        }
        ("revoke", [id]) => {
            ensure!(
                vault.peers.remove(&id.parse::<EndpointId>()?),
                "Eş kayıtlı değil"
            );
            vault.save(&path, &pass, false)?;
            println!("REVOKED");
        }
        ("pair-connect" | "connect", [_, _, _]) | ("pair-listen" | "listen", [_, _]) => {
            let peer = rest[0].parse::<EndpointId>()?;
            ensure!(
                peer.to_string() == rest[0] && peer != vault.key.public(),
                "Karşı cihazın tam kimliği gerekli"
            );
            let pairing = cmd.starts_with("pair-");
            if !pairing {
                ensure!(vault.peers.contains(&peer), "Eş kayıtlı değil");
            }
            let target = rest.get(2).map(|s| s.parse()).transpose()?;
            let purpose = if pairing {
                Purpose::Pair
            } else {
                Purpose::Ping
            };
            let lan = Lan::bind(
                vault.key.clone(),
                rest[1].parse()?,
                purpose,
                target.is_none(),
            )
            .await?;
            println!("BOUND {}", lan.address()?);
            io::stdout().flush()?;
            lan.exchange(peer, target).await?;
            if pairing {
                if vault.peers.insert(peer) {
                    vault.save(&path, &pass, false)?;
                }
                println!("PAIRED {peer}");
            } else {
                println!("OK {peer}");
            }
        }
        _ => bail!("Komut veya parametreler geçersiz. BUILD.md dosyasına bakın."),
    }
    Ok(())
}
