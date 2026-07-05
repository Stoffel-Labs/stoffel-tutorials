use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use stoffel::prelude::*;

use crate::client::{AttackerClient, TargetBoardClient};
use crate::private::RevealPolicy;

#[derive(Debug, Clone)]
pub struct LocalMpcConfig {
    pub parties: usize,
    pub threshold: usize,
    pub timeout: Duration,
    pub runner_path: Option<PathBuf>,
}

impl LocalMpcConfig {
    pub fn from_env(timeout: Duration) -> Self {
        Self {
            parties: 5,
            threshold: 1,
            timeout,
            runner_path: std::env::var_os("STOFFEL_RUN_BIN").map(PathBuf::from),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ShotCommand {
    pub reveal_policy: RevealPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizedShotResult {
    pub attacker: &'static str,
    pub target: &'static str,
    pub hit: bool,
    pub fresh_hit: bool,
    pub sunk: bool,
    pub reveal_policy: RevealPolicy,
}

pub struct PrivateBattleshipService {
    program_path: PathBuf,
    local_mpc: LocalMpcConfig,
}

impl PrivateBattleshipService {
    pub fn new(program_path: impl Into<PathBuf>, local_mpc: LocalMpcConfig) -> Self {
        Self {
            program_path: program_path.into(),
            local_mpc,
        }
    }

    pub async fn resolve_shot(
        &self,
        attacker_client: &AttackerClient,
        target_client: &TargetBoardClient,
        command: &ShotCommand,
    ) -> stoffel::Result<AuthorizedShotResult> {
        if attacker_client.player_id == target_client.player_id {
            return Err(stoffel::Error::InvalidInput(
                "attacker cannot target self".to_owned(),
            ));
        }
        if target_client.board_cells.is_empty() {
            return Err(stoffel::Error::InvalidInput(
                "target board requires at least one cell".to_owned(),
            ));
        }
        if target_client.board_cells.len() != target_client.hit_mask.len() {
            return Err(stoffel::Error::InvalidInput(format!(
                "board_cells and hit_mask must have equal length, got {} and {}",
                target_client.board_cells.len(),
                target_client.hit_mask.len()
            )));
        }
        if attacker_client.shot_index < 0
            || attacker_client.shot_index as usize >= target_client.board_cells.len()
        {
            return Err(stoffel::Error::InvalidInput(format!(
                "shot index {} is outside board length {}",
                attacker_client.shot_index,
                target_client.board_cells.len()
            )));
        }

        let generated_program = self.generated_program_path(target_client.board_cells.len())?;
        self.write_generated_program(&generated_program, target_client.board_cells.len())?;

        let mut builder = Stoffel::compile_file(&generated_program)?
            .parties(self.local_mpc.parties)
            .threshold(self.local_mpc.threshold)
            .honeybadger()
            .with_client_input(attacker_client.client_slot, &attacker_client.input_values())
            .with_client_input(target_client.client_slot, &target_client.input_values());

        if let Some(path) = &self.local_mpc.runner_path {
            builder = builder.local_runner_path(path);
        }

        let runtime = builder.build()?;
        runtime.validate_client_inputs()?;

        let values = runtime
            .local_network()
            .entry("main")
            .timeout(self.local_mpc.timeout)
            .run()
            .await?;

        let encoded = decode_i64(&values, "encoded shot result")?;
        Ok(AuthorizedShotResult {
            attacker: attacker_client.player_id,
            target: target_client.player_id,
            hit: encoded / 100 == 1,
            fresh_hit: (encoded / 10) % 10 == 1,
            sunk: encoded % 10 == 1,
            reveal_policy: command.reveal_policy,
        })
    }

    fn generated_program_path(&self, board_len: usize) -> stoffel::Result<PathBuf> {
        let crate_dir = self
            .program_path
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| {
                stoffel::Error::InvalidInput(format!(
                    "program path {} must look like <crate>/src/main.stfl",
                    self.program_path.display()
                ))
            })?;
        let dir = crate_dir.join("target/generated-stoffel");
        fs::create_dir_all(&dir).map_err(|error| {
            stoffel::Error::InvalidInput(format!(
                "failed to create generated program directory {}: {error}",
                dir.display()
            ))
        })?;
        Ok(dir.join(format!("battleship_{board_len}_cells.stfl")))
    }

    fn write_generated_program(
        &self,
        generated_program: &Path,
        board_len: usize,
    ) -> stoffel::Result<()> {
        let generated_dir = generated_program.parent().ok_or_else(|| {
            stoffel::Error::InvalidInput("generated program path has no parent".to_owned())
        })?;
        let src_dir = self.program_path.parent().ok_or_else(|| {
            stoffel::Error::InvalidInput(format!(
                "program path {} has no parent src directory",
                self.program_path.display()
            ))
        })?;
        fs::copy(
            src_dir.join("mpc_helpers.stfl"),
            generated_dir.join("mpc_helpers.stfl"),
        )
        .map_err(|error| {
            stoffel::Error::InvalidInput(format!(
                "failed to copy mpc_helpers.stfl into {}: {error}",
                generated_dir.display()
            ))
        })?;
        let helper_source = fs::read_to_string(&self.program_path).map_err(|error| {
            stoffel::Error::InvalidInput(format!(
                "failed to read battleship source {}: {error}",
                self.program_path.display()
            ))
        })?;
        fs::write(
            generated_program,
            battleship_program_source(board_len, &helper_source)?,
        )
        .map_err(|error| {
            stoffel::Error::InvalidInput(format!(
                "failed to write generated battleship Stoffel program {}: {error}",
                generated_program.display()
            ))
        })
    }
}

fn battleship_program_source(board_len: usize, helper_source: &str) -> stoffel::Result<String> {
    let helper_prefix = helper_source
        .split_once("\ndef main()")
        .map(|(prefix, _)| prefix)
        .ok_or_else(|| {
            stoffel::Error::InvalidInput("battleship source is missing def main()".to_owned())
        })?;

    Ok(format!(
        r#"{helper_prefix}

# Generated by the Rust SDK tutorial app for a {board_len}-cell target board.
# The static src/main.stfl includes the same generalized private shot-transition
# helper and a small 2x2 CLI walkthrough. This shell changes only ClientStore
# input loading for the current board size.

def main() -> int64:
  var l = {l}
  var kappa = 4
  var board: list[Share] = []
  var hit_mask: list[Share] = []

  var i = 0
  while i < {board_len}:
    var cell: secret int64 = ClientStore.take_share(1, i)
    board.append(cell)
    i = i + 1

  i = 0
  while i < {board_len}:
    var seen: secret int64 = ClientStore.take_share(1, i + {board_len})
    hit_mask.append(seen)
    i = i + 1

  var remaining_before: secret int64 = ClientStore.take_share(1, {remaining_index})
  var shot_index: secret int64 = ClientStore.take_share(0, 0)
  return resolve_private_shot(board, hit_mask, remaining_before, shot_index, {board_len}, l, kappa).reveal()
"#,
        board_len = board_len,
        remaining_index = board_len * 2,
        l = bit_width(board_len.max(2))
    ))
}

fn bit_width(value: usize) -> usize {
    usize::BITS as usize - (value - 1).leading_zeros() as usize
}

fn decode_i64(values: &[Value], label: &str) -> stoffel::Result<i64> {
    values
        .first()
        .and_then(Value::as_i64)
        .ok_or_else(|| stoffel::Error::Computation(format!("expected i64 {label}, got {values:?}")))
}
