//! Live state: what each screen shows. Kept apart from the [`crate::model::Project`]
//! because it is not part of the document: taking a scene is not undoable and
//! does not make the project "edited".

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ids::{SceneId, ScreenId};
use crate::model::Project;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LiveState {
    pub screens: BTreeMap<ScreenId, ScreenLive>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ScreenLive {
    /// On air.
    pub program: Option<SceneId>,
    /// Cued (Studio mode).
    pub preview: Option<SceneId>,
}

impl LiveState {
    pub fn screen(&self, id: ScreenId) -> ScreenLive {
        self.screens.get(&id).copied().unwrap_or_default()
    }

    /// Drops what no longer exists after a document change or undo: removed
    /// screens, and scenes that were deleted.
    pub fn retain_valid(&mut self, project: &Project) {
        self.screens.retain(|id, _| project.screen(*id).is_some());
        for live in self.screens.values_mut() {
            for slot in [&mut live.program, &mut live.preview] {
                if slot.is_some_and(|s| project.scene(s).is_none()) {
                    *slot = None;
                }
            }
        }
    }
}
