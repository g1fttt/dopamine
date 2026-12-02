use crate::game::StudioHeader;
use crate::game::material_system::Material;

use crate::math::Mat4x4;
use crate::virtual_method;

use std::borrow::Cow;
use std::ffi::{CStr, c_char};
use std::mem::MaybeUninit;

#[repr(C)]
pub struct Engine;

impl Engine {
  pub fn player_info(&self, index: i32) -> Option<PlayerInfo> {
    let mut info = MaybeUninit::<PlayerInfo>::zeroed();

    if !self.player_info_raw(index, info.as_mut_ptr()) {
      return None;
    }

    Some(unsafe { info.assume_init() })
  }
}

impl Engine {
  virtual_method!(fn player_info_raw[8](&self, index: i32, player_info: *mut PlayerInfo) -> bool);
  virtual_method!(pub fn local_player_index[12](&self) -> i32);
  virtual_method!(pub fn max_clients[21](&self) -> i32);
  virtual_method!(pub fn is_in_game[26](&self) -> bool);
  virtual_method!(pub fn world_to_screen_matrix[36](&self) -> &Mat4x4);
}

#[derive(Debug)]
#[repr(C)]
pub struct PlayerInfo {
  name: [c_char; 32],
  pad: [u8; 176],
}

impl PlayerInfo {
  pub fn name(&self) -> Cow<'_, str> {
    let bytes =
      unsafe { std::slice::from_raw_parts(self.name.as_ptr().cast::<u8>(), self.name.len()) };

    match CStr::from_bytes_until_nul(bytes) {
      Ok(cstr) => cstr.to_string_lossy(),
      Err(_) => String::from_utf8_lossy(bytes),
    }
  }
}

// TODO: Use `IClientRenderable *pRenderable` instead of `int entity_index`
#[repr(C)]
pub struct ModelRenderInfo {
  pad: [u8; 68],
  pub entity_index: i32,
}

#[repr(C)]
pub struct ModelRender;

impl ModelRender {
  pub fn override_material(&self, new_material: &Material) {
    self.forced_material_override(Some(new_material));
  }

  pub fn reset_material(&self) {
    self.forced_material_override(None);
  }
}

impl ModelRender {
  virtual_method!(fn forced_material_override[1](&self, new_material: Option<&Material>)
    where (i32: 0 /* NORMAL */));
}

#[repr(C)]
pub struct ModelInfo;

impl ModelInfo {
  virtual_method!(pub fn studio_header<'a>[28](&self, model: &Model) -> Option<&'a StudioHeader>);
}

#[repr(C)]
pub struct Model;
