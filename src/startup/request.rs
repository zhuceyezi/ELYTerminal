use std::{env, ffi::OsString, os::unix::ffi::OsStrExt, path::PathBuf};

use anyhow::{Context as _, bail, ensure};
use serde::{Deserialize, Serialize};

use crate::{
    settings::SettingsStore,
    term::{
        Launch, Quote,
        shell::{self, ShellIntegration},
    },
};

/// One external launch, with paths kept as Unix bytes on the wire.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub directory: Vec<u8>,
    pub command: Vec<String>,
    pub new_window: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    hold: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub activation_token: Option<String>,
}

impl Request {
    pub fn parse(arguments: Vec<OsString>, cwd: PathBuf) -> anyhow::Result<Self> {
        let mut args = arguments.into_iter();
        let mut directory = cwd.clone();
        let mut directory_option = false;
        let mut named_folder = false;
        let mut command = Vec::new();
        let mut new_window = false;
        let mut hold = false;
        let mut title = None;
        while let Some(argument) = args.next() {
            let bytes = argument.as_bytes();
            if argument == "--new-window" {
                new_window = true;
            } else if argument == "--noclose" {
                hold = true;
            } else if argument == "-T" {
                ensure!(title.is_none(), "startup: more than one -T");
                let value = args
                    .next()
                    .context("startup: -T requires a title")?
                    .into_string()
                    .map_err(|_| anyhow::anyhow!("startup: title is not UTF-8"))?;
                crate::settings::one_line("-T's title", &value)?;
                let value = value.trim();
                ensure!(!value.is_empty(), "startup: -T title is blank");
                title = Some(value.to_owned());
            } else if matches!(
                bytes,
                b"--working-directory"
                    | b"--workdir"
                    | b"--directory"
                    | b"--startingDirectory"
                    | b"-d"
            ) {
                ensure!(
                    !named_folder,
                    "startup: use a folder or a directory option, not both"
                );
                directory_option = true;
                directory = args
                    .next()
                    .context("startup: directory option needs a path")?
                    .into();
            } else if let Some(path) = [
                b"--working-directory=".as_slice(),
                b"--workdir=",
                b"--directory=",
                b"--startingDirectory=",
            ]
            .into_iter()
            .find_map(|prefix| bytes.strip_prefix(prefix))
            {
                use std::os::unix::ffi::OsStringExt;
                ensure!(
                    !named_folder,
                    "startup: use a folder or a directory option, not both"
                );
                directory_option = true;
                ensure!(!path.is_empty(), "startup: directory option needs a path");
                directory = OsString::from_vec(path.to_vec()).into();
            } else if argument == "-e" || argument == "--command" || argument == "--" {
                command = args
                    .map(|arg| {
                        arg.into_string()
                            .map_err(|_| anyhow::anyhow!("startup: command is not UTF-8"))
                    })
                    .collect::<anyhow::Result<_>>()?;
                ensure!(
                    !command.is_empty(),
                    "startup: command option needs a program"
                );
                break;
            } else if !bytes.starts_with(b"-") {
                ensure!(
                    !named_folder && !directory_option,
                    "startup: name one folder or use a directory option, not both"
                );
                directory = argument.into();
                named_folder = true;
            } else {
                bail!("startup: unknown option {argument:?}; use --help");
            }
        }
        if !directory.is_absolute() {
            directory = cwd.join(directory);
        }
        let request = Self {
            directory: directory.as_os_str().as_bytes().to_vec(),
            command,
            new_window,
            hold,
            title,
            activation_token: env::var("XDG_ACTIVATION_TOKEN").ok(),
        };
        request.validate()?;
        Ok(request)
    }

    pub fn directory(&self) -> PathBuf {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(self.directory.clone()).into()
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        if let Some(title) = &self.title {
            crate::settings::one_line("-T's title", title)?;
            ensure!(!title.trim().is_empty(), "startup: -T title is blank");
        }
        let path = self.directory();
        ensure!(
            path.is_absolute() && path.is_dir(),
            "startup: not an existing absolute directory: {}",
            path.display()
        );
        ensure!(
            !self.directory.contains(&0),
            "startup: directory contains NUL"
        );
        ensure!(
            self.command.iter().all(|arg| !arg.contains('\0')),
            "startup: command contains NUL"
        );
        Ok(())
    }

    /// Retains the exact command for later splits and duplicates.
    pub fn program(&self, shell: &str) -> crate::sessions::Program {
        let (shell, args, written) = match self.command.as_slice() {
            [] => (shell.to_owned(), Vec::new(), false),
            [command] => (
                "/bin/sh".to_owned(),
                vec!["-c".to_owned(), command.clone()],
                true,
            ),
            [command, args @ ..] => (command.clone(), args.to_vec(), true),
        };
        crate::sessions::Program {
            shell,
            args,
            written,
            hold: written && self.hold,
        }
    }

    pub fn launch(&self, cx: &gpui::App) -> anyhow::Result<Launch> {
        self.validate()?;
        let mut launch = shell::launch(
            &SettingsStore::get(cx).shell,
            &[],
            shell::Start::In(self.directory()),
            &cx.global::<ShellIntegration>().0,
        )?;
        if let Some(program) = self.command.first() {
            launch.program = Some(if self.command.len() == 1 {
                ("/bin/sh".into(), vec!["-c".into(), program.clone()])
            } else {
                (program.clone(), self.command[1..].to_vec())
            });
            launch.env.clear();
            launch.reports = false;
            launch.quote = Quote::Posix;
        }
        Ok(launch)
    }
}

#[cfg(test)]
mod tests;
