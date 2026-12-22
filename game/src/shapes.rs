//! 모형을 조립할 도형. 기본 도형의 크기는 모두 가로세로높이 1이고, GLB 부품은 게임의 미터 단위 그대로다.

use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;
use std::ops::Range;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    /// 인스턴스 색에 곱한다. 기본 도형은 흰색이다.
    pub color: Vec3,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Shape {
    Box,
    Ball,
    Cylinder,
    /// 뾰족한 끝이 위를 향한다.
    Cone,
    /// 구멍이 위아래로 뚫린 고리.
    Ring,
    /// 각진 바위나 보석.
    Rock,
    BearBody,
    BearArm,
    BearLeg,
}

const ALL: [Shape; 6] = [Shape::Box, Shape::Ball, Shape::Cylinder, Shape::Cone, Shape::Ring, Shape::Rock];
/// `ALL`에 이어지는 `Shape`와, GLB 안에서 그 부품의 이름.
const BEAR: [(Shape, &str); 3] = [(Shape::BearBody, "BearBody"), (Shape::BearArm, "BearArm"), (Shape::BearLeg, "BearLeg")];

/// 모든 도형의 정점과, `Shape` 순서대로 각 도형이 차지하는 범위.
pub fn build() -> (Vec<Vertex>, Vec<Range<u32>>) {
    let mut vertices = vec![];
    let mut ranges: Vec<_> = ALL
        .iter()
        .map(|shape| {
            let start = vertices.len() as u32;
            match shape {
                Shape::Box => cuboid(&mut vertices),
                Shape::Ball => lathe(&mut vertices, &arc(Vec2::ZERO, 0.5, 10, true), 18, false),
                Shape::Cylinder => lathe(&mut vertices, &straight(&[(0.0, 0.5), (0.5, 0.5), (0.5, -0.5), (0.0, -0.5)]), 18, false),
                Shape::Cone => lathe(&mut vertices, &straight(&[(0.0, 0.5), (0.5, -0.5), (0.0, -0.5)]), 14, false),
                Shape::Ring => lathe(&mut vertices, &arc(Vec2::new(0.42, 0.0), 0.08, 8, false), 24, false),
                Shape::Rock => {
                    let outline = [(0.0, 0.5), (0.32, 0.38), (0.5, 0.02), (0.36, -0.34), (0.0, -0.5)];
                    lathe(&mut vertices, &straight(&outline), 7, true);
                }
                Shape::BearBody | Shape::BearArm | Shape::BearLeg => unreachable!("GLB 부품"),
            }
            start..vertices.len() as u32
        })
        .collect();
    // 실행 파일에 넣으므로 따로 배포할 파일이 없다.
    ranges.extend(load(&mut vertices, include_bytes!("../assets/bear.glb"), &BEAR));
    (vertices, ranges)
}

/// GLB에서 이름이 맞는 부품을 차례로 읽는다. 재질은 기본 색만 쓴다.
// shortcut: 텍스처, 뼈대, 노드 변환을 읽지 않는다, 그런 모형을 들여올 때 추가한다
fn load(out: &mut Vec<Vertex>, glb: &[u8], parts: &[(Shape, &str)]) -> Vec<Range<u32>> {
    let file = gltf::Gltf::from_slice(glb).expect("GLB를 읽을 수 없습니다");
    let blob = file.blob.as_deref();
    parts
        .iter()
        .map(|(_, name)| {
            let start = out.len() as u32;
            let mesh = file.meshes().find(|m| m.name() == Some(name)).unwrap_or_else(|| panic!("GLB에 {name}이 없습니다"));
            for primitive in mesh.primitives() {
                let [r, g, b, _] = primitive.material().pbr_metallic_roughness().base_color_factor();
                let reader = primitive.reader(|_| blob);
                let positions: Vec<_> = reader.read_positions().expect("위치가 없습니다").collect();
                let normals: Vec<_> = reader.read_normals().expect("법선이 없습니다").collect();
                out.extend(reader.read_indices().expect("인덱스가 없습니다").into_u32().map(|i| Vertex {
                    position: positions[i as usize].into(),
                    normal: normals[i as usize].into(),
                    color: Vec3::new(r, g, b),
                }));
            }
            start..out.len() as u32
        })
        .collect()
}

/// 회전시킬 단면의 한 토막. x는 반지름, y는 높이.
struct Edge {
    from: (Vec2, Vec2),
    to: (Vec2, Vec2),
}

fn straight(points: &[(f32, f32)]) -> Vec<Edge> {
    points
        .windows(2)
        .map(|w| {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let normal = (b - a).perp().normalize();
            Edge { from: (a, normal), to: (b, normal) }
        })
        .collect()
}

/// `half`면 위에서 아래까지의 반원, 아니면 온 원.
fn arc(center: Vec2, radius: f32, steps: u32, half: bool) -> Vec<Edge> {
    let point = |i: u32| {
        let turn = if half { TAU / 2.0 } else { TAU };
        let (x, y) = (turn * i as f32 / steps as f32).sin_cos();
        let normal = Vec2::new(x, y);
        (center + normal * radius, normal)
    };
    (0..steps).map(|i| Edge { from: point(i), to: point(i + 1) }).collect()
}

fn lathe(out: &mut Vec<Vertex>, edges: &[Edge], segments: u32, flat: bool) {
    for i in 0..segments {
        let spin = |v: Vec2, i: u32| {
            let (sin, cos) = (TAU * i as f32 / segments as f32).sin_cos();
            Vec3::new(v.x * cos, v.y, v.x * sin)
        };
        for edge in edges {
            let corner = |(p, n): (Vec2, Vec2), i| Vertex { position: spin(p, i), normal: spin(n, i), color: Vec3::ONE };
            let quad = [corner(edge.from, i), corner(edge.from, i + 1), corner(edge.to, i + 1), corner(edge.to, i)];
            // 각진 도형은 한 면의 법선을 모두 같게 한다.
            let face = quad.iter().map(|v| v.normal).sum::<Vec3>().normalize();
            for k in [0, 1, 2, 0, 2, 3] {
                let v = quad[k];
                out.push(Vertex { normal: if flat { face } else { v.normal }, ..v });
            }
        }
    }
}

fn cuboid(out: &mut Vec<Vertex>) {
    for (normal, u) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
        for normal in [normal, -normal] {
            let v = normal.cross(u);
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                out.push(Vertex { position: (normal + u * a + v * b) / 2.0, normal, color: Vec3::ONE });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_fit_the_unit_box_and_face_outward() {
        let (vertices, ranges) = build();
        assert_eq!(ranges.len(), Shape::BearLeg as usize + 1);
        for (i, (shape, _)) in BEAR.iter().enumerate() {
            assert_eq!(*shape as usize, ALL.len() + i);
            let part = &vertices[ranges[*shape as usize].start as usize..ranges[*shape as usize].end as usize];
            assert!(!part.is_empty() && part.len() % 3 == 0);
            // 단위나 축이 틀리면 크기를 벗어난다.
            assert!(part.iter().all(|v| v.position.abs().max_element() < 1.3 && (v.normal.length() - 1.0).abs() < 1e-2));
        }
        for (shape, range) in ALL.iter().zip(ranges) {
            assert!(!range.is_empty() && range.len() % 3 == 0);
            for v in &vertices[range.start as usize..range.end as usize] {
                assert!(v.position.abs().max_element() <= 0.501, "{shape:?} {:?}", v.position);
                assert!((v.normal.length() - 1.0).abs() < 1e-3, "{shape:?} {:?}", v.normal);
                if *shape != Shape::Ring {
                    assert!(v.normal.dot(v.position) >= -1e-3, "{shape:?} 법선이 안쪽을 본다");
                }
            }
        }
    }
}
