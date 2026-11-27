/// The Kenney Fantasy Town Kit. 1 world unit = 1 storey (about 3 m).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pack {
    Town,
}

impl Pack {
    pub fn path(self, name: &str) -> String {
        match self {
            Pack::Town => format!("town/{name}.glb"),
        }
    }
}
