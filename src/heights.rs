// Copyright (C) 2026 ООО «Информ++». SPDX-License-Identifier: GPL-3.0-or-later
//! Индексы исходных вершин и рёбер для операций, которые меняют плановые координаты.
use crate::rings::{Pt, point_segment};
use rstar::{
    PointDistance, RTree,
    primitives::{GeomWithData, Line},
};
use serde_json::{Value as J, json};

type Vertex = GeomWithData<Pt, (usize, f64)>;
type Edge = GeomWithData<Line<Pt>, (usize, f64, f64)>;

#[derive(Default)]
pub struct Heights {
    vertices: RTree<Vertex>,
    edges: RTree<Edge>,
}

impl Heights {
    pub fn from_features<'a>(features: impl Iterator<Item = &'a J>) -> Self {
        Self::with_moves(features, &std::collections::HashMap::new())
    }

    pub fn with_moves<'a>(
        features: impl Iterator<Item = &'a J>,
        moved: &std::collections::HashMap<[u64; 2], Pt>,
    ) -> Self {
        let mut vertices = Vec::new();
        let mut edges = Vec::new();
        for f in features {
            for part in f["parts"].as_array().into_iter().flatten() {
                let mut prev = None;
                for p in part.as_array().into_iter().flatten() {
                    let (Some(x), Some(y), Some(z)) = (p[0].as_f64(), p[1].as_f64(), p[2].as_f64())
                    else {
                        prev = None;
                        continue;
                    };
                    let xy = moved
                        .get(&[x.to_bits(), y.to_bits()])
                        .copied()
                        .unwrap_or([x, y]);
                    vertices.push(Vertex::new(xy, (vertices.len(), z)));
                    if let Some((a, za)) = prev
                        && a != xy
                    {
                        edges.push(Edge::new(Line::new(a, xy), (edges.len(), za, z)));
                    }
                    prev = Some((xy, z));
                }
            }
        }
        Self {
            vertices: RTree::bulk_load(vertices),
            edges: RTree::bulk_load(edges),
        }
    }

    pub fn has_z(&self) -> bool {
        self.vertices.size() != 0
    }

    pub fn vertex(&self, xy: Pt, radius: f64) -> Option<f64> {
        self.vertices
            .nearest_neighbors(&xy)
            .into_iter()
            .filter(|v| v.distance_2(&xy) <= radius * radius)
            .min_by_key(|v| v.data.0)
            .map(|v| v.data.1)
    }

    pub fn along_edge(&self, xy: Pt) -> Option<f64> {
        let edge = self
            .edges
            .nearest_neighbors(&xy)
            .into_iter()
            .min_by_key(|e| e.data.0)?;
        let (_, t) = point_segment(xy, edge.geom().from, edge.geom().to);
        Some(edge.data.1 + t * (edge.data.2 - edge.data.1))
    }
}

/// Обходит координаты колец, полилиний и составных геометрий результата SDK.
pub fn restore(geometry: &mut J, height: &impl Fn(Pt) -> Option<f64>) {
    match geometry {
        J::Object(map) => map.values_mut().for_each(|g| restore(g, height)),
        J::Array(coords) => {
            if let (Some(x), Some(y)) = (
                coords.first().and_then(J::as_f64),
                coords.get(1).and_then(J::as_f64),
            ) {
                if let Some(z) = height([x, y]) {
                    coords.truncate(2);
                    coords.push(json!(z));
                }
            } else {
                coords.iter_mut().for_each(|g| restore(g, height));
            }
        }
        _ => {}
    }
}

pub fn features(layer: &J) -> impl Iterator<Item = &J> {
    layer.as_array().into_iter().flatten()
}

pub fn source_features(layer: &J) -> std::collections::HashMap<i64, &J> {
    features(layer)
        .enumerate()
        .map(|(i, f)| (f["id"].as_i64().unwrap_or(i as i64), f))
        .collect()
}
