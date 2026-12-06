// this just takes the flx_query.lua in as a string so it can compile with the Rust binary, then will call it from stdin
// this is better than using external crates - I think mlua, rlua and hlua can handle lua and rust
// but if I don't do this, it will not work from other directories, the flx_query won't be found etc.
pub const FLX_QUERY: &str = include_str!("flx_query.lua");