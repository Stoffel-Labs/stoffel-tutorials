pub mod app;
pub mod client;
pub mod domain;
pub mod plaintext;
pub mod repository;

#[allow(dead_code, unused_mut, unused_variables)]
pub mod stoffel_bindings {
    include!(concat!(env!("OUT_DIR"), "/stoffel_bindings.rs"));
}
