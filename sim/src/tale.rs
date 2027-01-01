//! 새 층들의 이야기. 누가 무슨 말을 하는지와, 길에서 언제 말을 꺼내는지를 적는다. 말하는 법은 `docs/REMAKE.md`의 3장을 따른다.

use glam::{Quat, Vec3};

use crate::camera::smooth;
use crate::belfry;
use crate::castle::Place;
use crate::folk::{Pose, Stand, Who};
use crate::roof::{AXIS, gutter, loft, ridge};
use crate::rpg::Event;
use crate::story::Speaker::{Boss, One, Seogi, Two};
use crate::story::{Line, Scene, cry, ease, say, shout, tease, wonder};
use crate::garden::hill;
use crate::{GATE_TICKS, RADIUS, World};

/// 두 사람이 깨어나는 우물가와, 서기가 잔을 들고 선 장작더미 앞. 처음 비추는 화면의 왼쪽이고 길을 막지 않는다.
pub const WAKE: Vec3 = Vec3::new(AXIS.x - 16.0, 0.0, -3.6);
const STAND: Vec3 = Vec3::new(AXIS.x - 18.6, 0.0, -4.2);
/// 풀이 돋은 모닥불과, 그 곁의 머리맡에 놓인 두 등. 등은 이 대사까지 땅에 있고, 둘은 그때까지 무릎을 꿇고 있다.
const HEARTH: Vec3 = Vec3::new(AXIS.x - 11.2, 0.0, -5.6);
const LAMPS: [Vec3; 2] = [Vec3::new(AXIS.x - 12.5, 0.0, -5.9), Vec3::new(AXIS.x - 12.3, 0.0, -6.5)];
const WEAR: usize = 3;
/// 둘이 이보다 떨어져 있으면 함께 보고 하는 말을 꺼내지 않는다.
const APART: f32 = 12.0;

/// 진 너새의 말이 끊기는 자리와 그 뒤의 침묵(틱).
pub(crate) const HUSH: usize = 3;
pub(crate) const BEAT: u32 = 150;
/// 마지막 말이 끝나고 둘이 말없이 마주 보는 틱.
pub(crate) const AFTER: u32 = 100;
/// 떠나는 너새를 배웅하는 틱.
pub(crate) const LEAVE: u32 = 130;
/// 말을 꺼내기 전에 눈에 띈 것을 말없이 비추는 틱.
pub(crate) const GLANCE: u32 = 50;
/// 진 너새가 지붕에 내려서는 데 걸리는 틱. 화면이 쓰러지는 너새를 비추는 동안 끝난다.
const LAND: f32 = 60.0;
/// 둘이 진 너새에게서 떨어져 서는 거리와 둘의 사이.
const AWAY: [f32; 2] = [4.6, 1.5];
/// 싸우기 전에 둘이 말하러 나와 서는 자리. 너새가 떠 있는 데에서 잰다. 층계 곁의 돌단과 바람기둥과 짝에게 막히지 않고 저마다 앞에서 비칠 만큼 벌려 선다.
const FRONT: [Vec3; 2] = [Vec3::new(-2.87, 0.0, 6.06), Vec3::new(-0.55, 0.0, 6.69)];
/// 당목이 지고 나서와 싸우기 전에 둘이 떨어져 서는 거리와, 당목에게서 본 둘의 사이의 반(도).
const KNELT: f32 = 4.4;
const MET: f32 = 6.0;
/// 진 반짝과 떨어져 서는 거리. 큰 몸을 앞에서 다 담는 눈이 둘의 앞에 들어간다.
const BOWED: f32 = 7.8;
const SIDE: f32 = 10.0;
/// 침묵 속에서 두 등이 가물거리는 때. 1초 사이를 두어 눈이 부신 깜박임이 되지 않게 한다.
const DIPS: [f32; 2] = [46.0, 106.0];

pub(crate) const ENTER: &[Line] = &[
    wonder(Two, "하룻밤에 장작을 이만큼 땠나."),
    say(One, "밤새 지켰나 보지. ...들켰군."),
    tease(One, "돌을 찾아 올려놓으면 할 말이 없을 거다."),
    say(Two, "머리맡에 등이 둘 있다. 하나씩 차자."),
    say(Seogi, "다들 마감돌을 올리지 못하게 해요. 문도 잠갔고요."),
    say(Two, "어제 일입니까?"),
    say(Seogi, "아니요. 좀 됐어요. 자세한 건 식구들한테 들으세요."),
    wonder(One, "며칠 앓아누웠나 보군. 쫓겨나기 전에 올리자."),
];

/// 길에서 눈에 띈 것. 꺼졌다 붙은 등, 그물, 장갑, 새 기와의 차례다.
pub(crate) const SIGHTS: [&[Line]; 4] = [
    &[
        wonder(Two, "등이 바람에 꺼졌다가 도로 붙었다."),
        say(One, "심지가 좋은가 보지."),
        say(Two, "손댄 사람이 없다."),
    ],
    &[
        wonder(One, "어디를 봐도 그물이다."),
        say(Two, "우리가 돌을 지고 오를 때는 하나도 없었다."),
        say(One, "너새 솜씨군. 손도 빠르다."),
    ],
    &[
        say(Two, "장갑이 일곱 켤레다. 왼쪽 것은 색이 다 빠졌다."),
        say(One, "맨 끝 것은 아직 새까맣다."),
    ],
    &[
        wonder(One, "기와를 새로 져다 놓았다. 아직도 고치는 중이군."),
        say(Two, "탑에 불이 켜져 있다. 너새는 저기 있다."),
        tease(One, "썰매길로 가면 금방이다. 눈 감고도 탄다."),
    ],
];

pub(crate) const BOSS: &[Line] = &[
    shout(Boss(Place::Roof), "내려가. 오늘 지붕은 닫았어."),
    say(Boss(Place::Roof), "...밥은 먹었냐."),
    say(One, "돌만 올리고 내려가겠습니다."),
    shout(Boss(Place::Roof), "돌 소리 하지 마. 허리의 등, 이리 내."),
    wonder(Two, "등은 왜 달라고 하십니까?"),
    shout(Boss(Place::Roof), "알 것 없어. 안 주면 내가 뗀다."),
];

pub(crate) const WON: &[Line] = &[
    cry(Boss(Place::Roof), "...됐다. 그만하자. 다친 데는 없냐."),
    say(Two, "다들 말을 안 해 줍니다. 무슨 일이 있었습니까?"),
    cry(Boss(Place::Roof), "너희는 그날..."),
    cry(Boss(Place::Roof), "그물은 그 뒤에 쳤어."),
];

/// 2층의 길에서 눈에 띈 것. 당직 숙소의 새로 갠 두 침상이다. 말은 이 층을 오르는 동안 여기서 한 번뿐이다.
pub(crate) const BEDS: &[Line] = &[
    say(Two, "침상이 여섯인데, 둘은 빈 것이다."),
    wonder(Two, "곁에 새로 깎은 부목이 쌓여 있다. 쓴 자국은 없다."),
    say(One, "...잘 개어 놓았군."),
];

pub(crate) const COUNT: &[Line] = &[
    say(Boss(Place::Belfry), "내려온 사람, 넷. 있어야 할 사람, 여섯. 다시 센다."),
    wonder(Two, "허리에 종추가 달려 있다. 종에서 다 떼어 냈다."),
    say(One, "돌만 올리고 내려가겠습니다."),
    shout(Boss(Place::Belfry), "작업 중지. 바람이 세다. 등부터 내려놓아라."),
    say(One, "바람은 잤습니다. 안 무겁습니다."),
    shout(Boss(Place::Belfry), "내려가라. 두 번 말했다."),
];

/// 1P가 처음으로 거짓말을 하고, `AVERT`째 말이 오기 전의 침묵에 2P가 고개를 돌린다.
pub(crate) const TALLY: &[Line] = &[
    cry(Boss(Place::Belfry), "일을 물렸다. 분명히 물렸다. 그런데 세지 않았다."),
    say(One, "우리는 내려왔습니다."),
    cry(Boss(Place::Belfry), "...내려왔다. 둘. 그렇게 적는다."),
    ease(Boss(Place::Belfry), "종추다. 마당에 걸어 두어라. 때가 되면 다시 단다."),
];
const AVERT: usize = 2;
/// 허리에 찬 종추를 알아보는 말과, 그것을 떼어 내미는 말.
const BELT: usize = 1;
const GIVE: usize = 3;
/// 종추를 내미는 당목의 `Boss::act`. 진 뒤에만 쓰고 `Boss::ticks`가 함께 흐른다.
pub const HANDS: u32 = 900;
pub(crate) const SHAME: u32 = 100;

/// 새로 갠 침상의 자리: 반지름과 각과 높이. 왼쪽 것은 거울이다. `belfry::lodge`의 침상과 같다.
const MADE: [f32; 3] = [19.6, 128.0, 21.7];

/// 비출 것이 있는 자리와, 다가가 비출 거리와 사람 쪽에서 옆과 위로 돈 각. 없으면 사람의 어깨 너머로 멀리 본다.
pub(crate) type Look = (Vec3, Option<[f32; 3]>);

/// `line`째 대사에서 얼굴 대신 비출 것. 그다음 말부터는 말하는 이를 본다. 당목과 마주 선 장면의 자리는 그의 발에서 오른쪽, 위, 앞으로 잰다.
pub(crate) fn look(scene: Scene, line: usize) -> Option<Look> {
    if matches!(scene, Scene::Sight(Place::Keep, _) | Scene::Enter(Place::Keep) | Scene::Cellar(_) | Scene::Supper) {
        return crate::keep::tale::look(scene, line);
    }
    if matches!(scene, Scene::Sight(Place::Glass, _) | Scene::Enter(Place::Glass)) {
        return crate::glass::tale::look(scene, line);
    }
    Some(match (scene, line) {
        (Scene::Enter(Place::Roof), 0) => (HEARTH + Vec3::Y * 0.4, Some([3.4, 0.6, 0.45])),
        (Scene::Enter(Place::Roof), WEAR) => (LAMPS[0].midpoint(LAMPS[1]) + Vec3::Y * 0.2, Some([1.25, 1.2, 0.4])),
        (Scene::Sight(Place::Roof, 0), 0) => (lamp() + Vec3::Y * 2.0, Some([3.2, -0.5, 0.02])),
        (Scene::Sight(Place::Roof, 1), 0) => (loft::at(8.5, 0.0, loft::SLACK), None),
        (Scene::Sight(Place::Roof, 2), 0) => (loft::at(loft::RAIL[0], 0.4, loft::RAIL[1] - 0.5), Some([4.5, 0.0, 0.02])),
        (Scene::Sight(Place::Belfry, 0), 0) => (bed(1.0), Some([4.2, 0.5, 0.3])),
        (Scene::Boss(Place::Belfry), BELT) => (Vec3::new(-0.34, 1.95, 0.35), Some([2.3, 0.35, 0.05])),
        (Scene::Won(Place::Belfry), GIVE) => (Vec3::new(-0.35, 1.85, 0.5), Some([3.6, 0.45, 0.10])),
        // 새 기와 더미를 본 다음 고개를 들어 탑을 본다.
        (Scene::Sight(Place::Roof, 3), 0) => (ridge::spot(ridge::GOODS[1][0], 0.0, ridge::YARD[3]) + ridge::ways()[1] * ridge::GOODS[1][1] + Vec3::Y * 0.5, Some([3.0, -1.0, 0.4])),
        (Scene::Sight(Place::Roof, 3), 1) => (ridge::spot(10.0, 0.0, 32.0), None),
        // 두 그릇과 그 위의 등.
        (Scene::Sight(Place::Steeple, 0), 0) => (crate::steeple::board::SERVE + Vec3::Y * 3.5, Some([14.0, 1.0, 0.0])),
        _ => return None,
    })
}

/// 비출 것을 그 말이 끝날 때까지 놓지 않는지. 내민 종추와 당목의 얼굴이 한 화면에 들고, 겹친 그림자는 말하는 내내 보인다.
pub(crate) fn stays(scene: Scene, line: usize) -> bool {
    gives(scene, line) || scene == Scene::Sight(Place::Glass, crate::glass::tale::SHADOWS)
}

fn gives(scene: Scene, line: usize) -> bool {
    scene == Scene::Won(Place::Belfry) && line == GIVE || scene == Scene::Won(Place::Keep) && line + 1 == crate::keep::tale::WON.len()
}

/// 대사 앞에 사람을 말없이 비추는 틱.
pub(crate) fn pause(scene: Scene, line: usize) -> u32 {
    match scene {
        Scene::Won(Place::Belfry) if line == AVERT => SHAME,
        Scene::Won(Place::Glass) if line == crate::glass::tale::THREE => BEAT,
        _ => 0,
    }
}

/// `side`(오른쪽이 1) 길의 새로 갠 침상.
fn bed(side: f32) -> Vec3 {
    let [r, a, y] = MADE;
    belfry::spot(belfry::LODGE, r, side * a, y)
}

/// 2층의 길에서 말을 꺼낸다. 두 길이 갈라져 있으므로 누구든 갠 침상을 지날 때이고, 둘 다 숙소의 땅에 서 있을 때다. 길은 침상에서 5쯤 안쪽으로 지난다.
pub(crate) fn watch(w: &mut World) {
    let near = |p: &crate::Player| [1.0, -1.0].iter().any(|&side| (p.pos - bed(side)).with_y(0.0).length() < 6.0 && p.pos.y < MADE[2] + 3.0);
    let mut people = w.players.iter().flatten().peekable();
    let ready = people.peek().is_some() && w.reveal.is_none() && w.room() == Some(belfry::LODGE) && w.players.iter().flatten().any(near) && people.all(|p| p.active() && p.ground.is_some());
    if ready {
        w.tell(Scene::Sight(Place::Belfry, 0));
    }
}

/// 진 너새의 원점이 내려설 자리. 탑에 붙거나 지붕 밖에 떠서 졌으면 안쪽 지붕의 고리로 옮긴다.
pub(crate) fn landing(b: &crate::boss::Boss) -> Vec3 {
    let c = hill::center(b);
    let out = (b.pos - c).with_y(0.0);
    (c + out.normalize_or(b.facing) * out.length().clamp(5.5, 12.5)).with_y(b.home.y)
}

fn lamp() -> Vec3 {
    gutter::AXIS + gutter::LAMP
}

/// 발이 `feet`인 사람 앞에 `SIGHTS[n]`의 것이 보이는지.
fn seen(w: &World, n: usize, feet: Vec3) -> bool {
    let inside = loft::local(feet);
    match n {
        0 => w.room() == Some(1) && gutter::dry(&w.level, gutter::LOW) >= 0.4 && feet.distance(lamp()) < 9.0,
        1 => w.room() == Some(2) && (38.0..58.0).contains(&loft::along(feet).0),
        2 => w.room() == Some(2) && (4.0..11.0).contains(&inside.z) && (inside.y - loft::SLACK).abs() < 1.5 && loft::tight(&w.level) < 0.01,
        _ => w.room() == Some(4) && (91.0..110.0).contains(&(feet - ridge::AXIS).with_y(0.0).length()),
    }
}

/// 서기를 우물가에 세우고, 모두 땅에 모여 섰을 때 말을 꺼낸다. 말하는 동안 세상이 멈추므로 아무도 공중에 매달지 않는다.
pub(crate) fn step(w: &mut World) {
    let here = w.room() == Some(0) && w.players.iter().flatten().any(|p| p.pos.distance(WAKE) < 60.0);
    w.folk.retain(|_| here);
    if here && w.folk.is_empty() {
        w.folk.push(Stand { who: Who::Seogi, feet: STAND, facing: (WAKE - STAND).normalize(), pose: Pose::Rest, since: w.tick });
    }
    for s in w.folk.iter_mut().filter(|s| s.pose != Pose::Rest) {
        (s.pose, s.since) = (Pose::Rest, w.tick);
    }
    let new = |w: &World, n: usize| w.story && !w.told.contains(&Scene::Sight(Place::Roof, n));
    let dark = 1.0 - gutter::dry(&w.level, gutter::LOW);
    // 등은 잠깐만 꺼져 있다. 뛰던 사람은 화면이 등으로 간 사이에 디디던 자리에 세운다.
    if dark > 0.3 && w.reveal.is_none() && new(w, 0) && w.players.iter().flatten().all(|p| p.active() && p.grind.is_none() && seen(w, 0, p.pos) && seen(w, 0, p.safe)) {
        w.set_down();
    }
    let feet: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active() && p.ground.is_some() && p.grind.is_none()).map(|p| p.pos - Vec3::Y * RADIUS).collect();
    let all = feet.len() == w.players.iter().flatten().count();
    if w.reveal.is_some() || !all || feet.iter().any(|f| f.distance(feet[0]) > APART) {
        return;
    }
    if here && feet[0].distance(WAKE) < APART && w.tell(Scene::Enter(Place::Roof)) {
        w.folk.iter_mut().for_each(|s| (s.pose, s.since) = (Pose::Talk, w.tick));
        w.players.iter_mut().flatten().for_each(|p| p.facing = (STAND - p.pos).with_y(0.0).normalize_or(p.facing));
    }
    if let Some(n) = (0..SIGHTS.len()).find(|&n| new(w, n) && seen(w, n, feet[0])) && w.tell(Scene::Sight(Place::Roof, n)) && n == 0 && dark > 0.0
        && let Some(talk) = &mut w.talk
    {
        // 꺼진 등이 도로 붙는 것을 보고 나서 말한다.
        talk.wait = (dark * GATE_TICKS * 3.0) as u32 + 30;
    }
}

impl World {
    /// 뛰던 사람을 디디던 자리에 세운다. 화면이 옮겨 가는 사이라 보이지 않는다.
    pub(crate) fn set_down(&mut self) {
        for p in self.players.iter_mut().flatten().filter(|p| p.ground.is_none()) {
            p.seat(p.safe, p.facing);
            p.ground = Some(Vec3::Y);
        }
    }

    /// 진 너새의 말을 듣도록, 싸우느라 흩어진 둘을 화면이 쓰러지는 너새를 비추는 사이에 그 앞에 나란히 세운다. 방울에 싸인 사람은 꺼내고, 멈춘 세상에 걸려 있던 탄도 거둔다.
    pub(crate) fn gather(&mut self) {
        let Some(b) = self.level.floor.as_ref().and_then(|f| f.boss.as_ref()) else { return };
        if matches!(b.kind, Place::Belfry | Place::Keep | Place::Crystal | Place::Steeple) {
            let stone = b.kind == Place::Crystal;
            self.seat_stone();
            self.face_him(if stone { BOWED } else { KNELT });
            self.shots.clear();
            self.notices.retain(|n| !matches!(n.event, Event::Damage(_) | Event::Weak(_)));
            return self.film_fall();
        }
        let (at, c) = (landing(b).with_y(hill::center(b).y), hill::center(b));
        let (out, near) = (at - c, self.players.iter().flatten().map(|p| p.pos).next().unwrap_or(at));
        // 지붕의 고리를 따라 옆으로 비켜 선 두 자리. 사람이 있던 쪽을 고른다.
        let [left, right] = [1.0, -1.0].map(|side| [AWAY[0], AWAY[0] + AWAY[1]].map(|far| c + Quat::from_rotation_y(side * far / out.length()) * out));
        let feet = if left[0].distance(near) < right[0].distance(near) { left } else { right };
        self.line_up(feet, at);
        if let Some(b) = self.level.floor.as_mut().and_then(|f| f.boss.as_mut()) {
            b.facing = (feet[0].midpoint(feet[1]) - at).normalize();
        }
        self.shots.clear();
        // 멈춘 세상에서는 숫자도 늙지 않아, 말이 다 끝난 뒤에 마지막 한 방이 도로 떠오른다.
        self.notices.retain(|n| !matches!(n.event, Event::Damage(_) | Event::Weak(_)));
        self.film_fall();
    }

    /// 너새가 깨어나 말을 걸면, 층계 위에 겹쳐 선 둘을 그 앞으로 나와 세운다.
    pub(crate) fn meet(&mut self) {
        if matches!(self.place(), Place::Belfry | Place::Glass | Place::Keep | Place::Steeple) {
            self.face_him(MET);
            return self.film_fall();
        }
        let Some(b) = self.level.floor.as_mut().and_then(|f| f.boss.as_mut()) else { return };
        let at = b.pos.with_y(hill::center(b).y);
        let feet = FRONT.map(|off| at + off);
        b.facing = (feet[0] - at).normalize();
        self.line_up(feet, at);
        // 한 틱이라도 놀던 화면이 끼지 않게 곧바로 비춘다.
        self.film_fall();
    }

    /// 진 반짝은 홀의 가운데를 길이로 보고 앉는다. 어깨와 눈이 벽에 걸리지 않게 홀의 벽에서 떨어져 앉힌다.
    fn seat_stone(&mut self) {
        let Some(floor) = self.level.floor.as_mut() else { return };
        let center = floor.stage.center;
        if let (Some(b), Some(c)) = (floor.boss.as_mut().filter(|b| b.kind == Place::Crystal), center) {
            (b.pos.x, b.pos.z) = (b.pos.x.clamp(c.x - 30.0, c.x + 30.0), b.pos.z.clamp(c.z - 3.0, c.z + 3.0));
            b.prev_pos = b.pos;
        }
    }

    /// 당목이나 그렝이나 반짝에게서 `far`만큼 떨어진 데에 둘을 나란히 세우고 그가 둘을 보게 한다. 당목은 판의 가운데 쪽부터, 발밑이 단단하고 평평한 데를 고른다.
    fn face_him(&mut self, far: f32) {
        let Some(floor) = self.level.floor.as_ref() else { return };
        let Some(b) = floor.boss.as_ref() else { return };
        let (at, center) = (b.pos, floor.stage.center.unwrap_or(b.home));
        let near = self.players.iter().flatten().map(|p| p.pos).next().unwrap_or(center);
        let first = match b.kind {
            Place::Crystal if b.hp <= 0.0 => Vec3::X * far * if at.x < center.x { 1.0 } else { -1.0 },
            Place::Crystal => near - at,
            _ => center - at,
        };
        let way = [first, near - at].into_iter().map(|w| w.with_y(0.0)).find(|w| w.length() > far * 0.6).unwrap_or(b.facing).normalize_or(Vec3::NEG_X);
        let foot = |turn: f32| {
            let over = at + Quat::from_rotation_y(turn.to_radians()) * way * far + Vec3::Y * 2.0;
            self.level.ground_below(over).filter(|g| g.dist < 6.0).map(|g| over - Vec3::Y * g.dist).filter(|p| self.level.firm(*p))
        };
        let feet = [0.0, 35.0, -35.0, 70.0, -70.0, 120.0, -120.0, 180.0].into_iter().find_map(|turn| {
            let feet = [foot(turn + SIDE)?, foot(turn - SIDE)?];
            ((feet[0].y - feet[1].y).abs() < 0.3).then_some(feet)
        });
        let Some(feet) = feet else { return };
        self.line_up(feet, at.with_y(feet[0].y));
        if let Some(b) = self.level.floor.as_mut().and_then(|f| f.boss.as_mut()) {
            b.facing = (feet[0].midpoint(feet[1]) - at).with_y(0.0).normalize();
        }
    }

    /// 1P가 내려왔다고 말한 뒤의 침묵. 2P는 짝에게서 천천히 고개를 돌린다.
    pub(crate) fn avert(&mut self) {
        let away = self.players[0].as_ref().map(|p| p.pos);
        if let Some(p) = &mut self.players[1] {
            let to = away.map_or(p.facing.cross(Vec3::Y), |at| p.pos - at).with_y(0.0).normalize_or(p.facing);
            p.facing = p.facing.lerp(to, 0.035).normalize_or(to);
        }
    }

    /// 당목은 허리의 종추를, 그렝이는 도르래를 떼어 내민다. 말이 넘어가도 손은 내린 적이 없다.
    pub(crate) fn hand_over(&mut self) {
        let giving = self.talk.as_ref().is_some_and(|t| gives(t.scene, t.at()));
        if let Some(b) = self.level.floor.as_mut().and_then(|f| f.boss.as_mut()).filter(|_| giving) {
            b.ticks = if b.act == HANDS { b.ticks + 1 } else { 0 };
            b.act = HANDS;
        }
    }

    /// 두 사람을 `feet`에 세워 `at`을 보게 하고, 화면도 그 등 뒤로 자른다. 방울에 싸인 사람은 꺼낸다.
    fn line_up(&mut self, feet: [Vec3; 2], at: Vec3) {
        for (i, foot) in feet.into_iter().enumerate() {
            let Some(p) = &mut self.players[i] else { continue };
            if !p.active() {
                p.leave_bubble();
                self.heroes[i].recover();
            }
            p.seat(foot + Vec3::Y * RADIUS, (at - foot).normalize());
            p.ground = Some(Vec3::Y);
        }
        self.cut_cameras();
        self.unfilm();
    }

    /// 진 너새는 매달리거나 떠 있지 않고, 화면이 비추는 동안 날개로 지붕에 내려선다.
    pub(crate) fn land(&mut self) {
        let Some(n) = self.falling().filter(|_| self.place() == Place::Roof) else { return };
        let Some(b) = self.level.floor.as_mut().and_then(|f| f.boss.as_mut()) else { return };
        let [now, next] = [0.0, 1.0].map(|by| smooth(((n as f32 + by) / LAND).min(1.0)));
        b.prev_pos = b.pos;
        b.pos = if next < 1.0 { b.pos.lerp(landing(b), (next - now) / (1.0 - now)) } else { landing(b) };
    }

    /// 말을 마친 너새는 날개를 펴고 지붕을 떠난다. 천천히 떠올라 바깥으로 돌아서며 점점 빨라진다.
    pub(crate) fn fly_home(&mut self) {
        let Some(b) = self.level.floor.as_mut().filter(|f| f.place == Place::Roof).and_then(|f| f.boss.as_mut()).filter(|b| b.hp <= 0.0) else { return };
        (b.prev_pos, b.dazed) = (b.pos, 0);
        let high = b.pos.y - b.home.y;
        if high > 70.0 {
            return;
        }
        let out = (b.pos - hill::center(b)).with_y(0.0).normalize_or(b.facing);
        b.pos += Vec3::Y * (0.004 + high * 0.04).min(0.17) + out * (high * 0.02).min(0.32);
        b.facing = (b.facing + out * 0.08 * high.min(1.0)).normalize_or(out);
    }

    /// 처음 깨어나 아직 허리에 차지 않은 두 등이 놓인 자리. 그동안 둘은 불가에 무릎을 꿇고 있다.
    pub fn bedside(&self) -> Option<[Vec3; 2]> {
        let waking = match &self.talk {
            Some(t) => t.scene == Scene::Enter(Place::Roof) && t.at() <= WEAR,
            None => self.story && self.place() == Place::Roof && self.room() == Some(0) && self.reveal.is_some() && !self.told.contains(&Scene::Enter(Place::Roof)),
        };
        waking.then_some(LAMPS)
    }

    /// 허리의 등 둘의 밝기. 너새가 그날의 말을 꺼내다 멈추거나 반짝이 불 셋을 말하면 두 번 꺼질 듯 가물거린다. 등의 불빛에 곱해서 그린다.
    pub fn lamp(&self) -> f32 {
        let near = |t: u32, at: f32| { let off = t as f32 - at; (1.0 - off.abs() / if off < 0.0 { 12.0 } else { 30.0 }).max(0.0) };
        let beat = self.talk.as_ref().filter(|t| t.wait > 0).and_then(|t| pause(t.scene, t.at()).checked_sub(t.wait).map(|age| (t.scene, age)));
        // 거짓말 뒤의 침묵에서는 한 번 가물거린다.
        if let Some((Scene::Won(Place::Belfry), age)) = beat {
            return 1.0 - 0.95 * near(age, DIPS[0]);
        }
        if let Some(t) = self.faltering() {
            return 1.0 - 0.9 * DIPS.map(|at| near(t, at - 26.0)).into_iter().sum::<f32>();
        }
        // 불 셋의 말 뒤에는 너새의 때와 같이 두 번이다.
        let Some(t) = beat.map(|b| b.1).or_else(|| self.talk.as_ref().and_then(|t| t.hush())) else { return 1.0 };
        1.0 - 0.9 * DIPS.map(|at| near(t, at)).into_iter().sum::<f32>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::{FALL, Speaker, Talk};
    use crate::{Input, Level};

    const JUMP: Input = Input { jump: true, ..Input::IDLE };

    fn scenes() -> impl Iterator<Item = Scene> {
        [Scene::Enter(Place::Roof), Scene::Boss(Place::Roof), Scene::Won(Place::Roof), Scene::Sight(Place::Belfry, 0), Scene::Boss(Place::Belfry), Scene::Won(Place::Belfry), Scene::Enter(Place::Glass), Scene::Boss(Place::Glass), Scene::Won(Place::Glass), Scene::Chat(Boss(Place::Crystal), crate::chat::GUEST)].into_iter().chain((0..crate::glass::tale::SIGHTS.len()).map(|n| Scene::Sight(Place::Glass, n))).chain((0..2).map(|n| Scene::Chat(Boss(Place::Belfry), n))).chain((0..SIGHTS.len()).map(|n| Scene::Sight(Place::Roof, n))).chain((0..3).map(|n| Scene::Chat(Boss(Place::Roof), n)))
    }

    fn world(level: Level, players: &[usize], ready: impl Fn(&mut World)) -> World {
        let mut w = World::new(level);
        w.story = true;
        ready(&mut w);
        players.iter().for_each(|&i| w.join(i));
        w.cut_cameras();
        w
    }

    /// 짝이 없어도 같은 말을 하고, 상자에 들어가며, 아직 밝히지 않은 이름과 세월을 입 밖에 내지 않는다.
    #[test]
    fn one_alone_hears_the_same_words() {
        let spoken = |scene, solo| {
            let mut talk = Talk::new(scene, solo);
            let mut all = vec![talk.line().text];
            while talk.advance() {
                if all.last() != Some(&talk.line().text) {
                    all.push(talk.line().text);
                }
            }
            all
        };
        for scene in scenes() {
            let lines = spoken(scene, true);
            assert_eq!(lines, spoken(scene, false));
            assert!(lines.len() > 1 && lines.iter().all(|l| l.chars().count() <= 70), "{scene:?}");
            for word in ["버팀", "매듭", "장여", "서기", "년", "해째", "일곱 해"] {
                assert!(lines.iter().all(|l| !l.contains(word)), "{scene:?} {word}");
            }
        }
    }

    /// 혼자든 둘이든 처음부터 끝까지 가면 깨어난 말부터 차례로 한 번씩만 나오고, 서기는 첫 방에만 서 있다.
    #[test]
    fn the_road_tells_its_story_once_and_in_order() {
        let order: Vec<Scene> = [Scene::Enter(Place::Roof)].into_iter().chain((0..SIGHTS.len()).map(|n| Scene::Sight(Place::Roof, n))).chain([Scene::Boss(Place::Roof), Scene::Won(Place::Roof)]).collect();
        std::thread::scope(|s| {
            for players in [&[0][..], &[1], &[0, 1]] {
                let order = &order;
                s.spawn(move || {
                    let mut w = world(Level::of(Place::Roof), players, |_| {});
                    let mut dark = false;
                    while w.finished.is_none() {
                        assert!(w.time() < 60 * 300, "{players:?} {:?}", w.told);
                        let tick = w.tick;
                        w.step([w.bot(0), w.bot(1)]);
                        // 문을 지나느라 멈춘 동안에는 떠나는 방의 사람이 남아 있다.
                        assert!(w.tick == tick || w.folk.len() == usize::from(w.room() == Some(0)), "{players:?}");
                        if let Some(talk) = &w.talk {
                            // 등은 꺼진 것을 비추다가, 도로 붙은 다음에 말한다.
                            let dry = gutter::dry(&w.level, gutter::LOW);
                            assert!(talk.scene != order[1] || if talk.wait > 0 { talk.wait < 120 } else { dry == 1.0 }, "{players:?} {dry}");
                            dark |= talk.scene == order[1] && (0.2..0.7).contains(&dry);
                            assert!(w.players.iter().flatten().all(|p| p.active() && p.ground.is_some()), "{players:?} {:?}", talk.scene);
                            assert!(talk.scene != order[0] || w.folk[0].pose == Pose::Talk);
                        }
                    }
                    assert_eq!(&w.told, order, "{players:?}");
                    assert!(dark, "{players:?}: 꺼진 등을 보지 못했다");
                    assert_eq!(w.falls, 0, "{players:?}");
                });
            }
        });
    }

    /// 다른 이정표에서 이어 하면 깨어나는 말을 하지 않고, 이 층을 떠나면 옛 층의 이야기가 나오지 않는다.
    #[test]
    fn the_first_scene_stays_at_the_well() {
        for mut w in [world(crate::garden::nest::level(), &[0, 1], |w| w.face_boss(0)), world(Level::of(Place::Roof), &[0, 1], |w| assert!(w.start_in(2)))] {
            (0..600).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!w.told.contains(&Scene::Enter(Place::Roof)) && w.folk.is_empty());
            w.talk = None;
            w.enter(Place::Hub);
            (0..120).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!w.story && w.talk.is_none());
        }
    }

    /// 너새는 깨자마자 말을 걸고, 지면 한 번만 무너진다. 말을 끊은 사이에 두 등이 두 번 가물거리고 나서 마지막 말이 온다.
    /// 어디에 떠서 졌든 첫마디 전에 지붕에 내려서고, 방울에 싸였거나 그 밑에 있던 사람도 그 앞에 나란히 선다.
    #[test]
    fn the_lamps_dip_twice_before_the_last_words() {
        for (players, from, down) in [(&[0][..], Vec3::new(-12.0, 0.0, 0.0), None), (&[1], Vec3::new(3.6, 8.0, 0.0), Some(1)), (&[0, 1], Vec3::new(14.0, 6.0, 17.0), Some(0)), (&[0, 1], Vec3::new(-8.0, 9.0, 2.0), Some(1))] {
            let mut w = world(crate::garden::nest::level(), players, |w| w.face_boss(0));
            while w.talk.is_none() {
                assert!(w.tick < 600);
                w.step([w.bot(0), w.bot(1)]);
            }
            assert_eq!(w.told, [Scene::Boss(Place::Roof)]);
            w.talk = None;
            let b = w.level.floor_mut().boss.as_mut().unwrap();
            (b.phase, b.shield, b.hp) = (9, 0, 1.0);
            let c = hill::center(b);
            b.pos = c + from + Vec3::Y * 1.8;
            let at = b.pos;
            for (i, p) in w.players.iter_mut().enumerate() {
                let Some(p) = p else { continue };
                p.seat(landing(w.level.floor.as_ref().unwrap().boss.as_ref().unwrap()).with_y(RADIUS), Vec3::X);
                if down == Some(i) {
                    p.enter_bubble();
                    w.heroes[i].hp = 0.0;
                }
            }
            assert!(w.strike_boss(1e6, None, at));
            let (mut fell, mut hush, mut lights, mut last, mut after) = (0, vec![], vec![], None, 0);
            for n in 0..6000 {
                let Some(talk) = &w.talk else { break };
                assert_eq!(talk.scene, Scene::Won(Place::Roof));
                fell += u32::from(w.falling().is_some());
                assert!(w.falling().is_none() || talk.hush().is_none());
                if w.falling().is_none() {
                    let b = w.level.floor.as_ref().unwrap().boss.as_ref().unwrap();
                    let far = (b.pos - c).with_y(0.0).length();
                    assert!(b.pos == b.prev_pos && b.pos.y == 1.8 && far > hill::TOWER[0] + 2.0 && far < hill::CORE - 2.0, "{players:?} {:?}", b.pos - c);
                    let level = &w.level;
                    assert!(w.players.iter().flatten().all(|p| p.active() && p.ground.is_some() && level.firm(p.pos - Vec3::Y * RADIUS) && (4.0..7.0).contains(&(p.pos - b.pos).with_y(0.0).length())));
                    assert!(!w.notices.iter().any(|n| matches!(n.event, Event::Damage(_) | Event::Weak(_))));
                    assert!(w.shots.is_empty() && w.heroes.iter().all(|h| h.hp > 0.0));
                    after += u32::from(talk.over());
                    // 진 너새는 처음부터 앞모습으로 말한다.
                    if talk.wait == 0 && talk.age > 1 && talk.line().who == Speaker::Boss(Place::Roof) {
                        let way = (w.cinema(1.0).unwrap().eye - b.pos).with_y(0.0);
                        assert!(way.normalize().angle_between(b.facing) < 0.9 && way.length() > 3.0, "{players:?} {from} {way}");
                    }
                }
                if talk.wait > 0 && let Some(t) = talk.hush() {
                    hush.push(t);
                    // 침묵이 흐르는 동안 둘은 땅에 나란히 있다.
                    let feet: Vec<Vec3> = w.players.iter().flatten().map(|p| p.pos).collect();
                    assert!(t == 0 || w.players.iter().flatten().all(|p| p.ground.is_some()) && feet.iter().all(|f| f.distance(feet[0]) < 1.5));
                    lights.push(w.lamp());
                }
                last = (talk.wait == 0).then(|| talk.line()).or(last);
                w.step([if n % 2 == 0 { JUMP } else { Input::IDLE }; 2]);
            }
            assert!(w.talk.is_none() && w.lamp() == 1.0);
            assert_eq!(last.map(|l| (l.who, l.text)), Some((Speaker::Boss(Place::Roof), "그물은 그 뒤에 쳤어.")));
            // 배웅은 버튼으로 넘길 수 있다.
            assert!((AFTER..AFTER + 3).contains(&after), "{after}");
            assert_eq!((fell, hush), (FALL, (0..BEAT).collect()));
            let dips = lights.windows(3).filter(|l| l[1] < 0.2 && l[1] < l[0] && l[1] <= l[2]).count();
            assert_eq!((dips, lights[0], lights[BEAT as usize - 1]), (2, 1.0, 1.0));
            // 말을 마치면 사라지지 않고 날개로 떠난다.
            let up = |w: &World| w.level.floor.as_ref().unwrap().boss.as_ref().unwrap().pos.y;
            let from = up(&w);
            (0..240).for_each(|_| {
                let last = up(&w);
                w.step([Input::IDLE; 2]);
                assert!((0.0..0.2).contains(&(up(&w) - last)));
            });
            assert!(up(&w) > from + 15.0, "{}", up(&w));
        }
    }

    /// 당목은 싸우기 전에도, 지고 나서도 둘과 마주 서서 말하고, 말하는 이는 늘 화면에 든다. 거짓말 뒤의 침묵에서는 2P가 고개를 돌리고 등이 한 번 가물거린다.
    #[test]
    fn dangmok_counts_before_and_after() {
        for (players, calm, won) in [&[0][..], &[1], &[0, 1]].into_iter().flat_map(|p| [(p, false, false), (p, false, true), (p, true, true)]) {
            let axis = belfry::AXIS[belfry::DIAL];
            let mut w = world(Level::of(Place::Belfry), players, |_| {});
            w.calm = calm;
            let mut boss = crate::boss::Boss::new(Place::Belfry, axis + Vec3::new(5.0, 1.4, 2.0), 1.5, 100.0);
            boss.hp = if won { 0.0 } else { 100.0 };
            let floor = w.level.floor_mut();
            (floor.boss, floor.stage.center) = (Some(boss), Some(axis));
            players.iter().for_each(|&i| w.players[i].as_mut().unwrap().seat(axis + Vec3::new(-9.0, crate::RADIUS, i as f32), Vec3::X));
            let scene = if won { Scene::Won(Place::Belfry) } else { Scene::Boss(Place::Belfry) };
            assert!(w.tell(scene));
            if !won {
                w.meet();
            }
            let (mut spoken, mut ticks, mut lights) = (vec![], 0, vec![]);
            while let Some(talk) = w.talk.clone() {
                ticks += 1;
                assert!(ticks < 60 * 60, "{players:?} {scene:?}");
                if talk.wait > 0 && pause(scene, talk.at()) > 0 {
                    lights.push(w.lamp());
                } else if talk.wait == 0 && talk.age > 0 && !talk.over() {
                    // 혼자면 짝의 말은 등에서 나온다. 그때도 말을 듣는 이가 보인다.
                    let who = talk.line().who;
                    let there = |n: usize| w.players[n].as_ref().or(w.players[1 - n].as_ref()).unwrap().pos + Vec3::Y * 0.6;
                    let at = match who { One => there(0), Two => there(1), _ => w.level.floor.as_ref().unwrap().boss.as_ref().unwrap().pos + Vec3::Y * 0.8 };
                    assert!(w.cinema(1.0).unwrap().frames(at), "{players:?} {calm} {scene:?} {} {who:?}", talk.at());
                    if spoken.last() != Some(&talk.at()) {
                        spoken.push(talk.at());
                    }
                }
                let jump = !w.players.iter().flatten().any(|p| p.held.jump);
                w.step([Input { jump, ..Input::IDLE }; 2]);
            }
            assert_eq!(spoken.len(), if won { TALLY } else { COUNT }.len(), "{players:?} {scene:?}");
            if won {
                assert_eq!(lights.len(), SHAME as usize);
                assert_eq!(lights.windows(3).filter(|l| l[1] < 0.3 && l[1] < l[0] && l[1] <= l[2]).count(), 1);
                if let [Some(a), Some(b)] = &w.players {
                    assert!(b.facing.dot((b.pos - a.pos).with_y(0.0).normalize()) > 0.8, "{}", b.facing);
                }
            }
        }
    }

    /// 갠 침상은 어느 길로 지나도 숙소에서 한 번 말한다. 떠 있거나 다른 방이면 말하지 않는다.
    #[test]
    fn either_road_finds_the_made_beds() {
        for (i, side) in [(0, 1.0), (1, -1.0)] {
            let mut w = world(Level::of(Place::Belfry), &[i], |_| {});
            watch(&mut w);
            assert!(w.talk.is_none());
            let at = bed(side);
            let over = belfry::spot(belfry::LODGE, 14.6, side * MADE[1], MADE[2]) + Vec3::Y * 1.0;
            let ground = w.level.ground_below(over).unwrap_or_else(|| panic!("{at}"));
            w.players[i].as_mut().unwrap().seat(over - Vec3::Y * (ground.dist - crate::RADIUS), Vec3::X);
            for _ in 0..400 {
                w.step([Input::IDLE; 2]);
            }
            assert!(w.told.contains(&Scene::Sight(Place::Belfry, 0)), "{side} {:?}", w.players[i].as_ref().unwrap().pos);
        }
    }
}
