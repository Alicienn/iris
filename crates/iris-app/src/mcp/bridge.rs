//! `iris mcp`: what an assistant starts. It relays its standard input and output to
//! the running Iris.
//!
//! Iris not running: the bridge starts it in the notification area and waits for its
//! server. The setting off: nothing is started, and the assistant is told, in its
//! own protocol, where to turn it on — a server that only failed would leave the
//! user reading a client's log to find out why.
//!
//! Nothing but the protocol may reach the standard output: the bridge logs nothing
//! there, and writes its own trouble to the standard error (which clients keep).

use super::{endpoint_path, read_endpoint, Endpoint};
use crate::paths::Paths;
use iris_mcp::{Args, Handler, Tool, ToolError, ToolResult};
use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

/// How long a starting Iris has to open its server. Under the 30 seconds assistants
/// give a server to answer its first message: past that they report a timeout and
/// never read why, so the bridge answers (that Iris did not come up) before they give up.
const START_WAIT: Duration = Duration::from_secs(22);

/// Windows sockets need `SystemRoot` to start: Winsock reads its providers' catalogue
/// from under it. An assistant that starts the bridge with a trimmed environment (the
/// desktop app's, for one) leaves it out, and then every `connect` fails, while the same
/// command typed in a terminal works. The bridge would wait out its 22 seconds and
/// report that "Iris did not answer", with nothing to say why. Put it back before the
/// first socket. No unsafe code here: `windir`, else the system drive's `Windows`,
/// else `C:\Windows`, and only a folder that holds `System32` is taken.
#[cfg(windows)]
fn restore_system_root() {
    use std::path::PathBuf;
    if std::env::var_os("SystemRoot").is_some() {
        return;
    }
    let lecteur = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
    let candidats = [
        std::env::var_os("windir").map(PathBuf::from),
        Some(PathBuf::from(format!("{lecteur}\\Windows"))),
        Some(PathBuf::from("C:\\Windows")),
    ];
    if let Some(dossier) = candidats
        .into_iter()
        .flatten()
        .find(|d| d.join("System32").is_dir())
    {
        std::env::set_var("SystemRoot", &dossier);
        if std::env::var_os("windir").is_none() {
            std::env::set_var("windir", &dossier);
        }
    }
}

#[cfg(not(windows))]
fn restore_system_root() {}

pub fn run(paths: &Paths) -> iris_types::Result<()> {
    restore_system_root();
    let reglages = crate::settings::Settings::load(paths.settings());
    if !reglages.mcp_enabled {
        return unavailable(
            "Iris's assistant access is off. Ask the user to turn on Settings › System › \
             \"Let an AI assistant use Iris\" in Iris, then reconnect.",
            None,
        );
    }

    let fichier = endpoint_path(paths);
    let paquet = in_app_package();
    let flux = match connect(&fichier) {
        Ok(f) => Ok(f),
        // Started from inside an app's package (the Claude app's Claude Code), an Iris
        // started here would run inside it too: what it writes would go to the
        // package's own copy of the profile, away from the Iris the user knows, and
        // its endpoint with it. Not started; the user opens Iris.
        Err(premiere) if paquet => Err(premiere),
        Err(premiere) => {
            eprintln!("iris mcp: first attempt failed: {premiere}");
            start_iris();
            let debut = Instant::now();
            loop {
                match connect(&fichier) {
                    Ok(f) => break Ok(f),
                    Err(e) if debut.elapsed() > START_WAIT => break Err(e),
                    Err(_) => std::thread::sleep(Duration::from_millis(300)),
                }
            }
        }
    };
    let flux = match flux {
        Ok(f) => f,
        // The last reason goes in the message: "did not answer" alone sent people to a
        // setting that was already on.
        Err(raison) => {
            let ouvrir = if paquet {
                "Ask the user to open Iris themselves (it is not started from here: this \
                 assistant runs inside an app package), and check"
            } else {
                "Ask the user to open Iris (and check"
            };
            return unavailable(
                &format!(
                    "Iris did not answer ({raison}). {ouvrir} Settings › System › \"Let an \
                     AI assistant use Iris\"), then reconnect. The status dot at the foot of \
                     Iris's window says whether the server runs.",
                ),
                Some(fichier),
            );
        }
    };
    relay(flux).map_err(iris_types::Error::from)
}

/// The running server, its token sent; or why not.
///
/// The credential store first, then the file: a bridge started from inside an app
/// package reads the package's copy of the file, which can be an old Iris's
/// (`read_endpoint_keyring`). Each place is tried, so a stale one costs a moment, not
/// the connection.
fn connect(fichier: &std::path::Path) -> Result<TcpStream, String> {
    let mut lieux: Vec<Endpoint> = Vec::new();
    for e in [super::read_endpoint_keyring(), read_endpoint(fichier)]
        .into_iter()
        .flatten()
    {
        if !lieux.contains(&e) {
            lieux.push(e);
        }
    }
    if lieux.is_empty() {
        return Err(format!(
            "no endpoint in the credential store nor in {}",
            fichier.display()
        ));
    }
    let mut raisons = Vec::new();
    for Endpoint { port, token } in lieux {
        match connect_to(port, &token) {
            Ok(f) => return Ok(f),
            Err(e) => raisons.push(e),
        }
    }
    Err(raisons.join("; "))
}

fn connect_to(port: u16, token: &str) -> Result<TcpStream, String> {
    let mut flux =
        TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_secs(2))
            .map_err(|e| format!("127.0.0.1:{port}: {e}"))?;
    flux.write_all(format!("{token}\n").as_bytes())
        .map_err(|e| format!("sending the key to 127.0.0.1:{port}: {e}"))?;
    let _ = flux.set_nodelay(true);
    Ok(flux)
}

/// This process runs with an app package's identity: started, directly or not, by a
/// packaged app (MSIX), whose children see a copy of `%LOCALAPPDATA%` of their own.
#[cfg(windows)]
#[allow(unsafe_code)]
fn in_app_package() -> bool {
    use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
    const APPMODEL_ERROR_NO_PACKAGE: u32 = 15700;
    let mut longueur: u32 = 0;
    // SAFETY: a length of zero and no buffer only asks whether there is a package and
    // how long its name is; nothing is written but `longueur`.
    let code = unsafe { GetCurrentPackageFullName(&mut longueur, std::ptr::null_mut()) };
    code != APPMODEL_ERROR_NO_PACKAGE
}

#[cfg(not(windows))]
fn in_app_package() -> bool {
    false
}

/// Iris in the notification area, on its own: closing the assistant must not take it
/// along, and it must not hold the assistant's pipes.
fn start_iris() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let mut commande = std::process::Command::new(exe);
    commande
        .arg("--tray")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        commande.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    if let Err(e) = commande.spawn() {
        eprintln!("iris mcp: could not start Iris: {e}");
    }
}

/// Both ways until either side stops.
fn relay(flux: TcpStream) -> std::io::Result<()> {
    let mut vers_iris = flux.try_clone()?;
    let mut depuis_iris = flux;

    // Iris → the assistant, each piece flushed at once: a client waits on its line.
    let retour = std::thread::spawn(move || {
        let mut sortie = std::io::stdout().lock();
        let mut tampon = [0u8; 16 * 1024];
        loop {
            match depuis_iris.read(&mut tampon) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if sortie.write_all(&tampon[..n]).is_err() || sortie.flush().is_err() {
                        break;
                    }
                }
            }
        }
    });

    // The assistant → Iris.
    let mut entree = std::io::stdin().lock();
    let mut tampon = [0u8; 16 * 1024];
    loop {
        match entree.read(&mut tampon) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if vers_iris.write_all(&tampon[..n]).is_err() {
                    break;
                }
            }
        }
    }
    // The assistant is gone: Iris closes its side, which ends the other thread.
    let _ = vers_iris.shutdown(std::net::Shutdown::Write);
    let _ = retour.join();
    Ok(())
}

/// Speaks MCP itself, with one tool that says why Iris cannot be reached.
fn unavailable(raison: &str, fichier: Option<std::path::PathBuf>) -> iris_types::Result<()> {
    eprintln!("iris mcp: {raison}");
    let entree = std::io::stdin().lock();
    let sortie = std::io::stdout();
    iris_mcp::serve(
        entree,
        sortie,
        &Unavailable {
            raison: raison.to_string(),
            fichier,
        },
    )
    .map_err(iris_types::Error::from)
}

struct Unavailable {
    raison: String,
    /// Where Iris's server is found, when the setting is on: asked again at each call.
    fichier: Option<std::path::PathBuf>,
}

impl Handler for Unavailable {
    fn tools(&self) -> Vec<Tool> {
        vec![Tool::read(
            "iris_status",
            "Why Iris cannot be reached",
            "Iris's tools are not available right now. Call this to learn why and what \
             the user should do.",
            json!({"type": "object", "properties": {}}),
        )]
    }

    fn call(&self, _name: &str, _args: &Args) -> ToolResult {
        // The reason was true when the bridge started. Iris may have come up since:
        // look again, and say so rather than repeat an answer that went stale.
        if let Some(fichier) = &self.fichier {
            match connect(fichier) {
                Ok(_) => {
                    return Ok(json!({
                        "status": "Iris is reachable now. This connection started before it \
                                   was, so reconnect the assistant's MCP server (in Claude \
                                   Code: /mcp, then Reconnect) to get Iris's tools.",
                        "earlier_problem": self.raison,
                    }));
                }
                Err(e) => {
                    return Err(ToolError::new(format!("{} Now: {e}.", self.raison)));
                }
            }
        }
        Err(ToolError::new(self.raison.clone()))
    }

    fn instructions(&self) -> String {
        self.raison.clone()
    }
}
