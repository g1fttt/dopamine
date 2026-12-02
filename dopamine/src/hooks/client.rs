use crate::app::App;
use crate::entities;
use crate::state::GameState;

use dopamine_sdk::client::{Client, FrameStage};
use dopamine_sdk::interfaces::engine;
use dopamine_sdk::{ClassId, Entity, Hook};

pub extern "C" fn level_init_post_entity(this: &Client) {
  App::with_mut(move |app| {
    (app.hooks.level_init_post_entity.original())(this);

    app.player_resource =
      entities::iter().find(|&ent| ent.networkable().client_class().id == ClassId::PlayerResource);
  });
}

pub extern "C" fn level_shutdown(this: &Client) {
  App::with_mut(move |app| {
    (app.hooks.level_shutdown.original())(this);

    app.player_resource = None;
  });
}

pub extern "C" fn frame_stage_notify(this: &Client, current_stage: FrameStage) {
  App::with_mut(move |app| {
    (app.hooks.frame_stage_notify.original())(this, current_stage);

    match current_stage {
      FrameStage::NetUpdateEnd => {
        // Fixing local player animations in thirdperson
        if let Some(local) = Entity::local_player()
          && local.is_alive()
        {
          local.update_client_side_animation();
        }
      }
      FrameStage::RenderEnd if engine().is_in_game() => {
        app.game_state.with_mut(GameState::collect);
      }
      _ => (),
    }
  });
}
