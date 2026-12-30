mod menu_events;
pub mod swap;
pub mod undress;
pub mod wardrobe;

pub fn install(base: usize) {
    undress::install(base);
    swap::install(base);
    wardrobe::install(base);
}
