use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use eframe::egui::Color32;
use crate::audio::{BGMKind, SFXKind};
pub const MAX_SANITY: i32 = 100;
//MADNESS
pub const LOW_SANITY: i32 = 35;
const SAVE_FILE: &str = "horror_progress.txt";

// ───────────────────────────── Kiểu dữ liệu ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NodeId {
    Restart, 
    Title,

    Start,
    Nightstand,
    Bed,
    UnderBedLight,
    LookUnderBed,
    StayStill,
    Mirror,
    MirrorLight,
    TouchMirror,
    TurnAwayMirror,
    Closet,
    OpenClosetSlightly,
    RunToDoor,
    LockedIn,
    TurnAround,
    Hallway,
    Nursery,
    Wall,
    Stairs,
    FigureLit,
    Daybreak,
    Lullaby,
    StayForever,
    Madness,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Item {
    Flashlight,
    Key,
    MusicBox,
}
impl Item {
    pub const ALL: [Item; 3] = [Item::Flashlight, Item::Key, Item::MusicBox];
    pub fn name(self) -> &'static str {
        match self {
            Item::Flashlight => "Flashlight",
            Item::Key => "Brass Key",
            Item::MusicBox => "Music Box",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Req {
    Item(Item),
    Sanity(i32),
}
impl Req {
    pub fn met(self, inv: &HashSet<Item>, sanity: i32) -> bool {
        match self {
            Req::Item(i) => inv.contains(&i),
            Req::Sanity(n) => sanity >= n,
        }
    }
    pub fn hint(self) -> String {
        match self {
            Req::Item(i) => format!("needs {}", i.name()),
            Req::Sanity(n) => format!("needs sanity >= {n}"),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Choice {
    pub label: &'static str,
    pub next: NodeId,
    pub sfx: Option<SFXKind>,
    pub req: Option<Req>,
}
impl Choice {
    pub fn new(label: &'static str, next: NodeId) -> Self {
        Self { label, next, sfx: Some(SFXKind::UISelect), req: None }
    }
    pub fn sfx(mut self, sfx: SFXKind) -> Self {
        self.sfx = Some(sfx);
        self
    }
    pub fn req(mut self, req: Req) -> Self {
        self.req = Some(req);
        self
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EndKind {
    Good,
    Neutral,
    Bad,
}
impl EndKind {
    pub fn color(self) -> Color32 {
        match self {
            EndKind::Good => Color32::from_rgb(74, 222, 128),
            EndKind::Neutral => Color32::from_rgb(147, 197, 253),
            EndKind::Bad => Color32::from_rgb(248, 113, 113),
        }
    }
}
#[derive(Clone, Copy)]
pub struct Ending {
    pub title: &'static str,
    pub kind: EndKind,
}
#[derive(Clone, Default)]
pub struct StoryNode {
    pub text: &'static str,
    pub bgm: Option<BGMKind>,
    pub enter_sfx: Option<SFXKind>,
    pub shake_on_enter: Option<(f32, f32)>,
    pub choices: Vec<Choice>,
    pub is_horror: bool,
    pub ending: Option<Ending>,
    pub sanity: i32,
    pub gives: Option<Item>,
    pub timer: Option<(f32, NodeId)>,
}
fn end(title: &'static str, kind: EndKind) -> Option<Ending> {
    Some(Ending { title, kind })
}
fn replay() -> Vec<Choice> {
    vec![Choice::new("REPLAY", NodeId::Restart), 
         Choice::new("MENU", NodeId::Title)]
}
fn back(to: NodeId) -> Choice {
    Choice::new("BACK", to)
}
pub fn story() -> &'static HashMap<NodeId, StoryNode> {
    static STORY: OnceLock<HashMap<NodeId, StoryNode>> = OnceLock::new();
    STORY.get_or_init(build_story)
}
fn build_story() -> HashMap<NodeId, StoryNode> {
    use BGMKind::*;
    use NodeId::*;
    use SFXKind::*;
    let mut n = HashMap::new();
    //BEDROOM NODE
    n.insert(Start, StoryNode {
        text: "You wake up in a dark room. Something shifts nearby. What do you check first?",
        bgm: Some(DarkRoomAmbience),
        enter_sfx: Some(Heartbeat),
        shake_on_enter: Some((3.0, 0.35)),
        choices: vec![
            Choice::new("BED", Bed),
            Choice::new("MIRROR", Mirror),
            Choice::new("CLOSET", Closet).sfx(CreakyDoor),
            Choice::new("NIGHTSTAND", Nightstand).sfx(CreakyDoor),
        ],
        ..Default::default()
    });
    n.insert(Nightstand, StoryNode {
        text: "The drawer groans open. A flashlight rolls into your palm. When the beam clicks on, the room seems to hold its breath.",
        bgm: Some(DarkRoomAmbience),
        gives: Some(Item::Flashlight),
        choices: vec![Choice::new("STAND UP", Start)],
        ..Default::default()
    });
    //BED NODE
    n.insert(Bed, StoryNode {
        text: "You see a bed, but not the thing under it. Cold breath brushes your ankle.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(Heartbeat),
        shake_on_enter: Some((3.5, 0.35)),
        sanity: -5,
        choices: vec![
            Choice::new("LOOK UNDER", LookUnderBed),
            Choice::new("SHINE LIGHT UNDER", UnderBedLight).req(Req::Item(Item::Flashlight)),
            Choice::new("STAY STILL", StayStill),
            back(Start),
        ],
        ..Default::default()
    });
    n.insert(UnderBedLight, StoryNode {
        text: "The beam finds dust, a lost sock, and a small brass key. The shadows peel back from the light like frightened animals.",
        bgm: Some(DarkRoomAmbience),
        sanity: 5,
        gives: Some(Item::Key),
        choices: vec![back(Start)],
        ..Default::default()
    });
    n.insert(LookUnderBed, StoryNode {
        text: "Two pale eyes blink back from the shadow. The mattress is pulled down from below.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(Scratching),
        shake_on_enter: Some((11.0, 0.50)),
        is_horror: true,
        choices: replay(),
        ending: end("Something Under the Bed", EndKind::Bad),
        ..Default::default()
    });
    n.insert(StayStill, StoryNode {
        text: "You hold your breath. The footsteps slowly fade toward the hallway. You will never know what they belonged to.",
        bgm: Some(DarkRoomAmbience),
        choices: replay(),
        ending: end("Held Breath", EndKind::Neutral),
        ..Default::default()
    });
    //MIRROR NODE
    n.insert(Mirror, StoryNode {
        text: "You see a mirror, but not the thing inside it. Your reflection smiles a second late.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(GlassTapping),
        shake_on_enter: Some((5.0, 0.25)),
        is_horror: true,
        sanity: -10,
        choices: vec![
            Choice::new("TOUCH GLASS", TouchMirror).sfx(GlassTapping),
            Choice::new("SHINE LIGHT", MirrorLight).req(Req::Item(Item::Flashlight)),
            Choice::new("TURN AWAY", TurnAwayMirror),
            back(Start),
        ],
        ..Default::default()
    });
    n.insert(MirrorLight, StoryNode {
        text: "The beam strikes the glass. Your reflection flinches, covers its face, and becomes only a reflection again. Relief floods in.",
        bgm: Some(DarkRoomAmbience),
        sanity: 10,
        choices: vec![back(Start)],
        ..Default::default()
    });
    n.insert(TouchMirror, StoryNode {
        text: "The glass is warm, and a hand presses against yours from the other side.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(Scratching),
        shake_on_enter: Some((10.0, 0.45)),
        is_horror: true,
        choices: replay(),
        ending: end("The Other Side", EndKind::Bad),
        ..Default::default()
    });
    n.insert(TurnAwayMirror, StoryNode {
        text: "You shut your eyes and step back into the dark. The room feels quiet again. Too quiet.",
        bgm: Some(DarkRoomAmbience),
        choices: replay(),
        ending: end("Eyes Closed", EndKind::Neutral),
        ..Default::default()
    });
    //CLOSET NODE
    n.insert(Closet, StoryNode {
        text: "You see a closet, but not the thing behind it. Fingernails scratch softly inside.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(Scratching),
        shake_on_enter: Some((9.0, 0.40)),
        is_horror: true,
        sanity: -10,
        choices: vec![
            Choice::new("PEEK INSIDE", OpenClosetSlightly).sfx(CreakyDoor),
            Choice::new("RUSH DOOR", RunToDoor).sfx(CreakyDoor),
            back(Start),
        ],
        ..Default::default()
    });
    n.insert(OpenClosetSlightly, StoryNode {
        text: "A thin slit of light reveals nothing inside, just a shadow standing right behind you.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(CreakyDoor),
        shake_on_enter: Some((12.0, 0.55)),
        is_horror: true,
        choices: replay(),
        ending: end("Behind You", EndKind::Bad),
        ..Default::default()
    });
    n.insert(RunToDoor, StoryNode {
        text: "You hit the door. It doesn't move. Locked. The scratching in the closet has stopped, and slow footsteps are crossing the room toward you.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(Heartbeat),
        shake_on_enter: Some((7.0, 0.30)),
        is_horror: true,
        sanity: -10,
        timer: Some((8.0, TurnAround)),
        choices: vec![
            Choice::new("UNLOCK DOOR", Hallway)
                .sfx(CreakyDoor)
                .req(Req::Item(Item::Key)),
            Choice::new("PULL THE HANDLE", LockedIn),
            Choice::new("TURN AROUND", TurnAround),
        ],
        ..Default::default()
    });
    n.insert(LockedIn, StoryNode {
        text: "You wrench the handle until your nails split. The door does not care. Behind you, the floorboards sigh.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(Scratching),
        shake_on_enter: Some((9.0, 0.45)),
        is_horror: true,
        choices: replay(),
        ending: end("Locked In", EndKind::Bad),
        ..Default::default()
    });
    n.insert(TurnAround, StoryNode {
        text: "You turn. It was already there, close enough to share your breath. Its face is a poor copy of yours.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(Scratching),
        shake_on_enter: Some((13.0, 0.60)),
        is_horror: true,
        choices: replay(),
        ending: end("Face to Face", EndKind::Bad),
        ..Default::default()
    });
    //HALLWAY NODE
    n.insert(Hallway, StoryNode {
        text: "The key turns. Beyond the door, a long hallway lit by one dying bulb. Laughter drifts from the far room. The walls seem to murmur.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(CreakyDoor),
        shake_on_enter: Some((4.0, 0.30)),
        sanity: -5,
        choices: vec![
            Choice::new("NURSERY", Nursery),
            Choice::new("PRESS EAR TO WALL", Wall).sfx(Scratching),
            Choice::new("STAIRS", Stairs),
            Choice::new("BACK TO ROOM", Start),
        ],
        ..Default::default()
    });
    n.insert(Nursery, StoryNode {
        text: "A music box sits on a tiny bed, playing a lullaby no one wound. When you close your fingers around it, the laughter stops. So does your pulse, for a second.",
        bgm: Some(DarkRoomAmbience),
        enter_sfx: Some(Heartbeat),
        is_horror: true,
        sanity: -10,
        gives: Some(Item::MusicBox),
        choices: vec![back(Hallway)],
        ..Default::default()
    });
    n.insert(Wall, StoryNode {
        text: "You press your ear to the wallpaper. Hundreds of tiny voices recite your name, your first address, the way you will die. It will not stop.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(Scratching),
        shake_on_enter: Some((8.0, 0.50)),
        is_horror: true,
        sanity: -40,
        choices: vec![back(Hallway)],
        ..Default::default()
    });
    //HALLWAY GOOD ENDING
    n.insert(Stairs, StoryNode {
        text: "The stairs smell of wet soil. At the bottom, a figure faces the front door, perfectly still, waiting for you to make a sound.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(Heartbeat),
        shake_on_enter: Some((5.0, 0.35)),
        is_horror: true,
        sanity: -10,
        timer: Some((12.0, TurnAround)),
        choices: vec![
            Choice::new("SNEAK PAST", Daybreak).req(Req::Sanity(50)),
            Choice::new("WIND MUSIC BOX", Lullaby).req(Req::Item(Item::MusicBox)),
            Choice::new("SHINE LIGHT", FigureLit).req(Req::Item(Item::Flashlight)),
            back(Hallway),
        ],
        ..Default::default()
    });
    n.insert(FigureLit, StoryNode {
        text: "The beam lands on its face: yours, older, soaked in tears. Its lips move without sound. Don't. Go. Out.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(Scratching),
        shake_on_enter: Some((12.0, 0.50)),
        is_horror: true,
        sanity: -25,
        choices: vec![
            Choice::new("LISTEN", StayForever),
            Choice::new("PUSH PAST", Daybreak).req(Req::Sanity(30)),
            back(Stairs),
        ],
        ..Default::default()
    });
    n.insert(Daybreak, StoryNode {
        text: "The front door opens. Gray dawn spills across the threshold. Whatever lives in the house does not follow you into the light. You do not look back.",
        bgm: Some(DarkRoomAmbience),
        enter_sfx: Some(CreakyDoor),
        choices: replay(),
        ending: end("Daybreak", EndKind::Good),
        ..Default::default()
    });
    n.insert(Lullaby, StoryNode {
        text: "The lullaby fills the stairwell. The figure sways, then folds slowly to the floor like a child falling asleep. You walk out through the front door, humming.",
        bgm: Some(DarkRoomAmbience),
        choices: replay(),
        ending: end("Lullaby", EndKind::Good),
        ..Default::default()
    });
    n.insert(StayForever, StoryNode {
        text: "You listen. It tells you why the front door can never open. You sit beside yourself on the bottom step. The house is warmer now.",
        bgm: Some(DarkRoomAmbience),
        choices: replay(),
        ending: end("Stay Forever", EndKind::Neutral),
        ..Default::default()
    });
    //MADNESS ENDING
    n.insert(Madness, StoryNode {
        text: "The whispers finally make sense, so you answer them. You are very calm now. The room is not dark anymore. It never was a room.",
        bgm: Some(TensionDrone),
        enter_sfx: Some(GlassTapping),
        shake_on_enter: Some((14.0, 0.80)),
        is_horror: true,
        choices: replay(),
        ending: end("Madness", EndKind::Bad),
        ..Default::default()
    });

    n
}
pub struct RunState {
    pub current: NodeId,
    pub sanity: i32,
    pub inventory: HashSet<Item>,
    pub visited: HashSet<NodeId>,
}

impl RunState {
    pub fn new() -> Self {
        Self {
            current: NodeId::Start,
            sanity: MAX_SANITY,
            inventory: HashSet::new(),
            visited: HashSet::new(),
        }
    }
    pub fn reset(&mut self) {
        *self = Self::new();
    }
    pub fn is_low_sanity(&self) -> bool {
        self.sanity < LOW_SANITY
    }
    pub fn enter(&mut self, mut id: NodeId, nodes: &HashMap<NodeId, StoryNode>) -> NodeId {
        if let Some(node) = nodes.get(&id) {
            if self.visited.insert(id) {
                self.sanity = (self.sanity + node.sanity).clamp(0, MAX_SANITY);
            }
            if let Some(item) = node.gives {
                self.inventory.insert(item);
            }
        }
        if self.sanity <= 0 && id != NodeId::Madness {
            id = NodeId::Madness;
            self.visited.insert(id);
        }
        self.current = id;
        id
    }
}
pub struct Progress {
    seen: HashSet<NodeId>,
    order: Vec<NodeId>,
}
impl Progress {
    pub fn load(nodes: &HashMap<NodeId, StoryNode>) -> Self {
        let mut order: Vec<NodeId> = nodes
            .iter()
            .filter(|(_, n)| n.ending.is_some())
            .map(|(id, _)| *id)
            .collect();
        order.sort_by_key(|id| nodes[id].ending.map(|e| (e.kind as u8, e.title)));

        let seen = match std::fs::read_to_string(SAVE_FILE) {
            Ok(raw) => {
                let titles: HashSet<&str> = raw.lines().map(str::trim).collect();
                order
                    .iter()
                    .copied()
                    .filter(|id| nodes[id].ending.is_some_and(|e| titles.contains(e.title)))
                    .collect()
            }
            Err(_) => HashSet::new(),
        };

        Self { seen, order }
    }
    pub fn order(&self) -> &[NodeId] {
        &self.order
    }
    pub fn seen_count(&self) -> usize {
        self.seen.len()
    }
    pub fn total(&self) -> usize {
        self.order.len()
    }
    pub fn is_seen(&self, id: &NodeId) -> bool {
        self.seen.contains(id)
    }
    pub fn mark_seen(&mut self, id: NodeId, nodes: &HashMap<NodeId, StoryNode>) -> bool {
        let is_new = self.seen.insert(id);
        if is_new {
            self.save(nodes);
        }
        is_new
    }
    pub fn reset(&mut self, nodes: &HashMap<NodeId, StoryNode>) {
        self.seen.clear();
        self.save(nodes);
    }
    fn save(&self, nodes: &HashMap<NodeId, StoryNode>) {
        let body = self
            .seen
            .iter()
            .filter_map(|id| nodes.get(id)?.ending)
            .map(|e| e.title)
            .collect::<Vec<_>>()
            .join("\n");
        let _ = std::fs::write(SAVE_FILE, body);
    }
}