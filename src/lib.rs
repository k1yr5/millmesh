//! # millmesh
//!
//! A sub-2 MB, dependency-free, pure-Rust 3D modeling engine for AI agents.
//!
//! * [`mesh`] — indexed triangle mesh, transforms, normals, measurements
//! * [`primitives`] — box, sphere, cylinder, cone, torus, extrude/prism, wedge, revolve
//! * [`csg`] — BSP-tree union, difference and intersection
//! * [`io`] — binary/ASCII STL and OBJ export, STL import
//! * [`dsl`] — `.mm` language: lexer, recursive-descent parser, evaluator
//! * [`json`] — std-only JSON parser/serializer
//! * [`mcp`] — stdio Model Context Protocol server

pub mod csg;
pub mod dsl;
pub mod io;
pub mod json;
pub mod mcp;
pub mod mesh;
pub mod primitives;

pub use dsl::{parse_program, DslError, ExportRecord, RunResult, Runner, Value};
pub use io::{export_obj, export_stl_ascii, export_stl_binary, import_stl, StlFormat};
pub use json::Json;
pub use mesh::{Mesh, Metrics};
