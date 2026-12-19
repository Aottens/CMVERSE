//! The output program, the half that knows no operating system: what it knows of displays (OUT-02), the GPU that draws
//! a screen onto a display (OUT-01, OUT-05), the pace of the refreshes (ENG-03), the judge of a run (MED-06) and the
//! feed that ties them together. What only one system has lives apart from this (ADR-004).

pub mod display;
pub mod feed;
pub mod follow;
pub mod gpu;
pub mod live;
pub mod measure;
pub mod memory;
pub mod pace;
pub mod paint;
pub mod pattern;
pub mod system;
