//! Account and unsigned-developer policy for CLI Play.
use super::*;

/// [`client`], playing as `who` for this launch only (`play --account`).
pub fn client_as(tag: &str, _who: Option<&str>) -> Result<Command, String> {
    if let Some(error) = game_architecture_launch_error(tag) {
        return Err(error);
    }
    let prepared_step = PlayStepTimer::start("checking prepared files");
    if let Err(e) = need_prepared(tag) {
        prepared_step.failed(PlayStepFailure::Unavailable);
        account::discard_unread_sessions();
        return Err(e);
    }
    prepared_step.done();
    let assets_step = PlayStepTimer::start("checking the game's assets");
    complete_assets(tag);
    assets_step.done();
    let index_step = PlayStepTimer::start("syncing the registry index");
    crate::browser::horizon::before_play(&game_home());
    index_step.done();
    let mut cmd = client_command(tag);
    append_game_args(&mut cmd);
    Ok(cmd)
}