//! 장면에 나와 서 있는 식구들. 누가 어디에 어떤 자세로 있는지만 적고, 모습은 `game::folk`가 그린다. 부딪히지 않는다.

use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Who {
    Seogi,
    Jangyeo,
    Dangmok,
    Byeotnwi,
    Greng,
    Neosae,
}

/// 이름은 모형의 자세 표(`rig.py`의 POSES)와 같다. 그 사람에게 없는 자세면 `Rest`로 선다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    Rest,
    Look,
    Talk,
    Walk,
    Write,
    Offer,
    Bow,
    Kneel,
    /// 그렝이의 자세: 곱자로 잰다, 다진다, 밧줄을 당긴다, 걸터앉는다.
    Measure,
    Stamp,
    Pull,
    Sit,
    /// 볕뉘가 국자로 그릇에 국을 푼다.
    Ladle,
    /// 서기가 식은 잔을 두 손으로 들고 있다, 마신다.
    Cup,
    Sip,
    /// 볕뉘가 무릎을 꿇고 버팀의 손에 부목을 맨다.
    Bind,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stand {
    pub who: Who,
    /// 발바닥의 자리와 보는 쪽.
    pub feet: Vec3,
    pub facing: Vec3,
    pub pose: Pose,
    /// 이 자세를 시작한 틱.
    pub since: u32,
}
