# Topoliner · RustGIS tool reference

In 0.1.4, open About on the Topoliner tab. The tools are arranged in two groups in the Tools pane. There are no duplicate buttons on the Plugins tab.

In the Tools pane, open Plugins › Topoliner. Choose the input layer, set the parameters and run the tool. Results appear as new layers.

Distances are in UTM metres and areas in square metres. Enter grouping field names separated by commas. Names in backticks are parameter IDs.

Checked against Topoliner 0.13.5 in QGIS 4.2.3. Enter a .txt path for the optional 1.01 report. Z settings apply to input geometry with elevations. Ordinary 2D layers remain two-dimensional.

[README](https://github.com/Valery35/topoliner-rustgis#readme) · [Русский](tools.ru.md)

### 1. Topology

- [1.01 Polygon topology check](#topologyaudit)
- [1.02 Line topology check](#lineaudit)
- [1.03 Polygon topology cleanup](#topologyfix)
- [1.04 Line topology cleanup](#linefix)
- [1.05 Node and vertex snapping](#topologyclean)
- [1.06 Insertion of missing nodes](#insertnodes)
- [1.07 Assembly check by attribute](#assemblycheck)
- [1.08 Contours into a coverage](#cutintocoverage)

### 2. Generalisation

- [2.01 Topology-preserving simplify](#topologysimplify)
- [2.02 Polygon borders as lines](#boundaries)
- [2.03 Coverage topology model](#coverage)

<a id="topologyaudit"></a>

## 1.01 Polygon topology check

Checks polygon topology and writes findings to a point layer.

| Field | Default | Description |
|---|---|---|
| Layer to check (polygons) · `input` | select a layer | The polygon layer to check. The layer is not modified, findings go to a separate point layer. |
| Tolerance (in metres of the UTM zone) · `tolerance` | 2.0 | The distance below which a discrepancy counts as a technical error. |
| Debris area threshold (in square metres of the UTM zone) · `area` | 1.0 | The area below which a fragment counts as technical debris. A reasonable starting point is the square of the tolerance. |
| Grouping field or fields (optional) · `fields` | — | Needed when the layer is not a single coverage, for example when zones of several seams lie in one layer. Features of different groups overlap by design, and without grouping each such overlap goes into overlaps, duplicates and nesting. Field names of the layer, comma-separated. |
| Cavity larger than this area is not counted as a gap (0 - ignore) · `cavity` | 0.0 | A cavity larger than this area is taken as part of the design and is not a finding. This is a pillar, a lake, an unmapped area. A small hole in a coverage is a defect, a very large one almost never is. |
| Find overlaps, duplicates and nested objects · `do_overlaps` | on | Pairwise comparison of features. On large layers this is the longest part of the check, and it can be switched off when only vertices and gaps are of interest. |
| Find gaps in the coverage · `do_gaps` | on | A gap is a hole in the union of the coverage. A gap that opens onto the outer edge is not a hole and is not found here. Vertex snapping closes it. |
| Find vertices without a node on a neighbour edge · `do_nodes` | on | A vertex of one feature lies on or near a neighbour's edge, and the neighbour has no node at that point. Such places hinder snapping and building the coverage model. |
| Report as a list · `report_file` | optional | A numbered list of findings. It gives the number, what is wrong, for which features and where exactly. The number matches the num field in the findings layer, so the list leads to the place on the map, and the feature identifier leads to it in the source data. The list is convenient to hand over to whoever prepared the data. Enter the path to a text file (.txt). |

**Output layers and attributes**

- Findings · `OUTPUT` — `num` — Number (int), `type` — Violation code (string), `label` — Violation (string), `severity` — Severity (string), `fid_a` — Feature (long), `fid_b` — Second feature (long), `value` — Value (double), `note` — Note (string), `grp` — Group (string).

<a id="lineaudit"></a>

## 1.02 Line topology check

Checks line topology and writes findings to a point layer.

| Field | Default | Description |
|---|---|---|
| Layer to check (lines) · `input` | select a layer | The line layer to check. The layer is not modified, findings go to a separate point layer. |
| Tolerance (in metres of the UTM zone) · `tolerance` | 2.0 | The distance below which a discrepancy counts as an error. An undershoot or overshoot shorter than the tolerance counts as debris. |
| Line length threshold (0 - ignore) · `min_length` | 0.0 | Lines shorter than this length go to the findings. |
| Find dangles, undershoots and overshoots · `do_dangles` | on | Three different cases at the end of a line. An undershoot or overshoot shorter than the tolerance counts as debris, a dangle is left to the operator. In a river network or a network of workings it is a mouth or a dead end. |
| Find crossings without a node · `do_crossings` | on | Lines cross, and neither of them has a vertex at the crossing point. |
| Find pseudo nodes · `do_pseudo` | off | Two lines meet at their ends, and nothing else is at that point. They can be merged. Off on purpose, many layers are split into segments deliberately. |

**Output layers and attributes**

- Findings · `OUTPUT` — `num` — Number (int), `type` — Violation code (string), `label` — Violation (string), `severity` — Severity (string), `fid_a` — Feature (long), `fid_b` — Second feature (long), `value` — Value (double), `note` — Note (string), `grp` — Group (string).

<a id="topologyfix"></a>

## 1.03 Polygon topology cleanup

Fixes everything that is certainly technical debris and leaves alone anything that may carry meaning.

| Field | Default | Description |
|---|---|---|
| Input layer (polygons) · `input` | select a layer | The polygon layer to clean. The layer is not modified, the result goes to a new layer. |
| Tolerance (in metres of the UTM zone) · `tolerance` | 2.0 | The maximum displacement of a vertex and the search radius for neighbouring edges. |
| Debris area threshold (in square metres of the UTM zone) · `area` | 1.0 | Fragments smaller than this threshold count as debris and are removed silently. Overlaps and gaps larger than the threshold are not modified. |
| Grouping field or fields (optional) · `fields` | — | Features of different groups are not snapped to each other and do not compete for area. Needed when several coverages lie in one layer, for example zones of different seams. Field names of the layer, comma-separated. |
| Snap vertices and nodes · `do_snap` | on | Merging of close vertices and insertion of missing nodes. Without this step the other steps work on an inconsistent coverage. |
| Repair invalid geometry · `do_valid` | on | Self-intersections and inverted rings. An edit that takes more than a quarter of a feature's area is cancelled, and the feature goes to the remaining problems. |
| Remove small overlaps · `do_overlaps` | on | Only a narrow strip, narrower than the tolerance, is subtracted. A wide overlap is a dispute over area, and it is left to the operator. |
| Fill small gaps · `do_gaps` | on | A gap smaller than the area threshold goes to the neighbour with the longest shared border. A gap larger than the threshold is not filled and goes to the remaining problems. |
| On overlap the area is kept by · `winner` | The larger object | The losing feature gives up the overlap strip. Choices: The larger object, The object with the smaller identifier. |
| Delete objects smaller than the area threshold · `drop_tiny` | off | Off by default. Deleting a feature destroys its attributes as well. Without this checkbox such features only go to the remaining problems layer. |
| Cavity larger than this area is not counted as a gap (0 - ignore) · `cavity` | 0.0 | A cavity larger than this area is taken as part of the design and is not a finding. This is a pillar, a lake, an unmapped area. A small hole in a coverage is a defect, a very large one almost never is. |
| Spike angle threshold, degrees · `spike` | 1.0 | A vertex is removed when the line turns back at it with an angle smaller than this value. A value of about one degree removes only obvious digitising artefacts. |
| Restore Z values · `keep_z` | on | Intersection operations work in plan, so Z is taken from the nearest original vertex. For coverages this is correct. For layers with a sharp change in height along a border, check the result. |
| Remaining problems · `remains` | on | Points where something cannot be fixed or is not allowed to be fixed. The fields are the same as in the findings layer of tool 1.01. |

**Output layers and attributes**

- Cleaned layer · `OUTPUT` — preserves input attributes.
- Remaining problems · `REMAINS` — `num` — Number (int), `type` — Violation code (string), `label` — Violation (string), `severity` — Severity (string), `fid_a` — Feature (long), `fid_b` — Second feature (long), `value` — Value (double), `note` — Note (string), `grp` — Group (string).

<a id="linefix"></a>

## 1.04 Line topology cleanup

Fixes what is certainly a digitising trace and leaves alone anything that may carry meaning.

| Field | Default | Description |
|---|---|---|
| Input layer (lines) · `input` | select a layer | The line layer to clean. The layer is not modified, the result goes to a new layer. |
| Tolerance (in metres of the UTM zone) · `tolerance` | 2.0 | The maximum displacement of a line end and the maximum length of a trimmed tail. |
| Line length threshold (0 - ignore) · `min_length` | 0.0 | Lines shorter than this length go to the remaining problems. They are deleted only with a separate checkbox. Deletion destroys the attributes as well. |
| Trim overshoots past a node · `do_trim` | on | A tail sticking out past a crossing is cut back to the crossing point. Only tails shorter than the tolerance are trimmed. |
| Close undershoots onto the neighbouring line · `do_close` | on | The end is moved to the projection, that is to the nearest point of the neighbouring edge. The displacement does not exceed the tolerance. |
| Insert missing nodes · `do_snap` | on | Snapping of ends and insertion of missing nodes into the edges of neighbouring lines. A vertex is never moved farther than the tolerance. |
| Delete lines shorter than the length threshold · `drop_short` | off | Off by default. Deleting a feature destroys its attributes as well. Without this checkbox such lines only go to the remaining problems. |
| Spike angle threshold, degrees · `spike` | 1.0 | A spike is a line turning back almost in place. An angle between the incoming and the outgoing edge smaller than this value counts as a spike. |
| Remaining problems · `remains` | on | Points where something cannot be fixed or is not allowed to be fixed. The fields are the same as in the findings layer of tool 1.02. |

**Output layers and attributes**

- Cleaned layer · `OUTPUT` — preserves input attributes.
- Remaining problems · `REMAINS` — `num` — Number (int), `type` — Violation code (string), `label` — Violation (string), `severity` — Severity (string), `fid_a` — Feature (long), `fid_b` — Second feature (long), `value` — Value (double), `note` — Note (string), `grp` — Group (string).

<a id="topologyclean"></a>

## 1.05 Node and vertex snapping

Brings the borders of neighbouring objects to an exact match without moving geometry further than the given tolerance.

| Field | Default | Description |
|---|---|---|
| Input layer (polygons or lines) · `input` | select a layer | A polygon or line layer. The layer is not modified, the result goes to a new layer. |
| Tolerance (in metres of the UTM zone) · `tolerance` | 2.0 | The maximum distance a vertex is allowed to move. It is also the search radius for neighbouring edges when inserting nodes. Take a little more than the real size of the discrepancies and clearly less than the length of the shortest meaningful edge. |
| Mode · `mode` | Merge vertices and insert nodes (full snap) | Full snapping closes gaps and reconciles nodes. Node insertion only does not change any existing coordinate, it is a safe first pass for checking the amount of edits. Choices: Merge vertices and insert nodes (full snap), Insert nodes only (vertices do not move), Merge vertices only. |
| Reference layer (optional) · `reference` | — | A layer that must not be touched. Its vertices become anchors, and the input layer is pulled to them. The reference itself is not modified. |
| Which object attracts which · `priority` | Larger objects attract smaller ones | Defines whose vertices stay in place when merging. Usually the large feature stays in place and the small one is pulled to it. Choices: By object order in the layer, Larger objects attract smaller ones. |
| Z value of an inserted node · `z_mode` | Interpolate along the edge | Interpolation keeps the shape of the edge in section. The second option is needed when nodes must match in height too. Choices: Interpolate along the edge, Take from the attracted vertex. |
| Insert nodes at edge intersections · `crossings` | on | Needed for crossings where edges cross each other and have no shared vertices. Node insertion by vertices does not close such a case, because there is nothing to insert there. |
| Do not modify objects narrower than the tolerance · `protect` | on | A feature narrower than the tolerance would have its opposite banks stuck together, and it would collapse into itself. With this checkbox it stays untouched and serves as an anchor. The neighbours are pulled to it. Without it such features are lost entirely. |
| If snapping broke the geometry · `repair` | Repair, and if that fails restore the original geometry | Vertex merging turns the shape inside out if a feature is narrower than the tolerance. The opposite banks stick together. The first option tries to repair, and if the repair takes more than a quarter of the area, it restores the feature to its original state. The second restores the original at once, and the borders of such a feature stay inconsistent. The third writes the result as it came out. Choices: Repair, and if that fails restore the original geometry, Restore the original geometry, Leave as is. |
| Check geometry validity before and after · `validate` | on | Counts invalid geometries at the input and at the output. On large layers the check takes noticeable time. |
| Edit points (optional) · `report` | off | A point at the place of each edit. The kind field names the kind of edit, the dist field holds the displacement. |

**Output layers and attributes**

- Snapped layer · `OUTPUT` — preserves input attributes.
- Edit points (optional) · `REPORT` — `kind` — Edit kind (string), `dist` — Displacement (double), `ring` — Ring (int).

<a id="insertnodes"></a>

## 1.06 Insertion of missing nodes

Adds nodes where a vertex of one object lies on the edge of another but no node is present.

| Field | Default | Description |
|---|---|---|
| Input layer (polygons or lines) · `input` | select a layer | A polygon or line layer. The layer is not modified, the result goes to a new layer. |
| Donor layer (optional) · `reference` | — | The source of nodes for the input layer. It is not modified and does not go into the result. Needed when the vertices of one layer lie on the edges of another. |
| Allowed vertex deviation from the edge · `eps` | 1e-06 | Protection against false positives, not a search tolerance. A node is placed only when a vertex lies on an edge closer than this value. The value matches the coordinate precision. Do not set metres here. |
| Insert nodes at edge intersections · `crossings` | on | The crossing point lies on both edges, so such an insertion does not change the shape or the area either. |
| Maximum number of passes · `max_passes` | 10 | An inserted node sometimes lands on an edge of a third feature itself, so the passes repeat while nodes are found. On a consistent coverage two or three are enough. If the limit is reached, the layer is not a coverage. The usual cause is overlapping features. |
| Inserted nodes (optional) · `report` | off | A point at the place of each inserted node. The dist field holds the offset of the vertex from the edge. |

**Output layers and attributes**

- Layer with nodes · `OUTPUT` — preserves input attributes.
- Inserted nodes (optional) · `REPORT` — `kind` — Node kind (string), `dist` — Offset from the edge (double).

<a id="assemblycheck"></a>

## 1.07 Assembly check by attribute

Checks whether each group of objects assembles into one whole body.

| Field | Default | Description |
|---|---|---|
| Layer (polygons or lines) · `input` | select a layer | A layer of polygons or lines. Features are assembled into groups by the value of the grouping fields. |
| Grouping field or fields · `fields` | — | Features with the same value of these fields are assembled into one body. Each body is checked for breaks and cavities. Field names of the layer, comma-separated. |
| Debris area threshold (in square metres of the UTM zone) · `area` | 1.0 | Inner rings smaller than the threshold are marked as technical debris. |
| Maximum gap within one body (in metres of the UTM zone) · `max_gap` | 0.0 | Parts farther apart than this distance count as separate bodies and are not a finding. Zero means that the group must assemble into one piece. Zero suits zones, blocks and panels. For isoline polygons and similar data set a value of several tolerances. |
| Interior rings are acceptable · `ignore_holes` | off | Switches off the search for cavities inside bodies. Needed where a cavity is part of the design, for example for isoline polygons. |

**Output layers and attributes**

- Assembly findings · `OUTPUT` — `num` — Number (int), `type` — Violation code (string), `label` — Violation (string), `severity` — Severity (string), `fid_a` — Feature (long), `fid_b` — Second feature (long), `value` — Value (double), `note` — Note (string), `grp` — Group (string).

<a id="cutintocoverage"></a>

## 1.08 Contours into a coverage

**Test two adjacent polygons.** Draw a polygon across their shared edge and extend it beyond the coverage. To keep the outer boundary, use the mode that inserts only the part inside the coverage. Compare the union areas before and after the operation and check for gaps along the shared edge. Repeat on the original layer using the mode that preserves existing polygons. Only the previously uncovered area should go to the new feature.

Puts drawn contours into a polygon coverage.

| Field | Default | Description |
|---|---|---|
| Coverage (polygons) · `input` | select a layer | The polygon coverage layer that receives the contours. The layer is not modified, the result goes to a new layer. |
| Contours (polygons) · `cut` | select a layer | Each feature of the layer is a separate contour. Contours are applied one by one, in layer order, and the result of each enters the coverage before the next one starts. A line is turned into a polygon by a buffer before it is cut in. |
| Overlay mode · `mode` | Overlay | Overlay gives the new feature the whole contour, the neighbours are trimmed. Clip leaves the neighbours their area, and the contour takes only free space. Inset gives the new feature what lies inside the coverage, and the area of the coverage does not change. Choices: Overlay, Clipping, Cutting in. |
| Area threshold (in square metres of the UTM zone) · `area` | 1.0 | A neighbour remainder smaller than this area is not kept as a separate feature and goes to the contour entirely. A piece of a neighbour smaller than this area does not go to the contour, and the neighbour stays as it was. Zero cuts everything that intersected, down to slivers of microns. |
| Allowed vertex deviation from the edge · `node_eps` | 1e-06 | The cut puts a vertex on the border between a neighbour and a third feature, and the third feature has no node at that point. The tool adds such nodes the way tool 1.06 does. The node is placed at the projection of the point onto the edge, so the shape and the area do not change. Zero switches the insertion off, and the cut leaves a violation behind. |
| Restore Z values · `keep_z` | on | The overlay works in plan, so the elevation of a vertex is taken from the nearest original edge. A vertex in the middle of an edge gets an elevation computed along that edge. Features the cut did not touch are carried over unchanged. |

**Output layers and attributes**

- Coverage with the contours · `OUTPUT` — preserves input attributes.

<a id="topologysimplify"></a>

## 2.01 Topology-preserving simplify

Thins out vertices so that a border shared by two neighbours stays shared.

| Field | Default | Description |
|---|---|---|
| Input layer (polygons or lines) · `input` | select a layer | A polygon or line layer. The layer is not modified, the result goes to a new layer. |
| Simplification tolerance (in metres of the UTM zone) · `tolerance` | 1.0 | The maximum deviation of the simplified line from the original. Zero means nothing is thinned out. |
| Thinning method · `method` | Douglas-Peucker (by deviation) | Douglas-Peucker measures the deviation of a vertex from the chord. It keeps corners and characteristic bends, but leaves facets on a smooth curve. Visvalingam measures the area of the triangle formed by three neighbouring vertices. On smooth lines the result is softer, but a sharp corner made of short edges may be cut off. The first suits borders of blocks and workings, the second suits isolines and river networks. Choices: Douglas-Peucker (by deviation), Visvalingam (by area). |
| Do not simplify arcs shorter than, vertices · `min_points` | 0 | Protection of short border segments. Zero switches it off. |
| Smoothing, number of passes (0 - no smoothing) · `smooth` | 0 | Corner cutting by the Chaikin scheme after thinning. The line stays inside the original, so no overshoots or new self-intersections appear. Smoothing runs along the same arcs, so the shared border of neighbours stays shared. Each pass roughly doubles the number of vertices, one or two passes are usually enough. |
| Precision for matching shared vertices · `grid` | 1e-06 | Vertices closer than this value count as one. Needed when neighbours are stored with different coordinate precision. This is not the simplification tolerance, do not set metres here. |
| Grouping field or fields (optional) · `fields` | — | Borders between features of different groups do not count as shared. Needed when several coverages lie in one layer. Field names of the layer, comma-separated. |
| Keep Z values · `keep_z` | on | Thinning works on plan coordinates, the elevation is carried over from the remaining vertices. |

**Output layers and attributes**

- Simplified layer · `OUTPUT` — preserves input attributes.

<a id="boundaries"></a>

## 2.02 Polygon borders as lines

Outputs the borders of a coverage as separate lines, from node to node.

| Field | Default | Description |
|---|---|---|
| Input layer (polygons) · `input` | select a layer | The polygon coverage layer. The layer is not modified. |
| Field whose values to record on both sides · `field` | — | The value of this field on both neighbours goes into the attributes of the line. For geological borders this is the seam on the left and the seam on the right. |
| Deviation when matching shared vertices · `node_eps` | 1e-06 | A vertex lying on a neighbour's edge closer than this value gets a node before the analysis. Without it the shared border is not recognised. The neighbours have different vertices, and the segment comes out as two lines. Vertices do not move. Zero switches it off. |
| Precision for matching shared vertices · `grid` | 1e-06 | Neighbour coordinates may be stored with different precision. The value makes such vertices count as one. It is not a tolerance. Do not raise it to metres. |

**Output layers and attributes**

- Borders · `OUTPUT` — `kind` — Kind code (string), `label` — Border kind (string), `fid_a` — Feature on one side (long), `fid_b` — Feature on the other side (long), `length` — Length (double), `val_a` — Value on one side (string), `val_b` — Value on the other side (string).

<a id="coverage"></a>

## 2.03 Coverage topology model

Breaks a coverage into nodes and arcs.

| Field | Default | Description |
|---|---|---|
| Input layer (polygons) · `input` | select a layer | The polygon coverage layer. The layer is not modified. |
| Deviation when matching shared vertices · `node_eps` | 1e-06 | Nodes are added before the analysis, otherwise the shared border is not recognised. Vertices do not move. |
| Precision for matching shared vertices · `grid` | 1e-06 | Neighbour coordinates may be stored with different precision. The value makes such vertices count as one. It is not a tolerance. Do not raise it to metres. |

**Output layers and attributes**

- Nodes · `NODES` — `node_id` — Node number (int), `degree` — Degree (int), `kind` — Node kind (string).
- Arcs · `ARCS` — `arc_id` — Arc number (int), `from_node` — Start node (int), `to_node` — End node (int), `left_fid` — Feature on the left (long), `right_fid` — Feature on the right (long), `length` — Length (double).
