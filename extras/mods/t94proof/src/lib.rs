//! Throwaway proof mod for #27272, #27273 and #27275 (never part of a pull request).
//! What it does is read from H:/hz94/mode.txt, so one build shows the game before and after.
use mod_api::{
    ClientHost, ClientTickPostEvent, Flow, Hooks, Identifier, ItemActivationEvent,
    ItemCountTextEvent, ItemStack, ModEntry, RenderLivingTintEvent, Side,
};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const MANIFEST_TOML: &str = include_str!("../horizon-mod.toml");
pub const BUILT: mod_api::__private::native::BuiltMod = mod_api::__private::native::BuiltMod {
    id: "t94proof",
    version: "0.1.0",
    side: Side::Client,
};

pub fn entry() -> ModEntry {
    ModEntry::new("t94proof", Box::new(Proof::default()))
}

#[derive(Default)]
pub struct Proof {
    mode: Mutex<Option<(Instant, String)>>,
}

impl Proof {
    fn mode(&self) -> String {
        let mut cached = self.mode.lock().unwrap();
        match &*cached {
            Some((at, mode)) if at.elapsed() < Duration::from_millis(500) => mode.clone(),
            _ => {
                let mode = std::fs::read_to_string("H:/hz94/mode.txt").unwrap_or_default();
                *cached = Some((Instant::now(), mode.clone()));
                mode
            }
        }
    }
}

fn diamond(host: &dyn ClientHost) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse("minecraft:diamond").ok()?)?;
    ItemStack::new(key, 1)
}

#[mod_api::horizon_mod]
impl Hooks for Proof {
    fn item_count_text(&self, _: &dyn ClientHost, event: &mut ItemCountTextEvent<'_>) {
        if !self.mode().contains("count") {
            return;
        }
        let count = event.stack.count();
        if count == 16 {
            event.text.clear();
        } else {
            *event.text = format!("x{count}");
            event.color = 0xFFFF_AA00;
        }
    }

    fn item_activation(&self, host: &dyn ClientHost, event: &mut ItemActivationEvent<'_>) -> Flow {
        let mode = self.mode();
        if mode.contains("totem_skip") {
            return Flow::Cancel;
        }
        if mode.contains("totem_swap")
            && let Some(stack) = diamond(host)
        {
            *event.stack = stack;
        }
        Flow::Continue
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if std::fs::remove_file("H:/hz94/show.txt").is_ok()
            && let Some(stack) = diamond(&*host)
        {
            let shown = host.show_item_activation(&stack);
            let _ = std::fs::write("H:/hz94/shown.txt", format!("{shown}"));
        }
    }

    fn render_living_tint(&self, _: &dyn ClientHost, event: &mut RenderLivingTintEvent<'_>) {
        if !self.mode().contains("tint") {
            return;
        }
        match event.entity.custom_name {
            Some("red") => event.tint = 0xFFFF_4040,
            Some("ghost") => event.tint = 0x60FF_FFFF,
            Some("blue") => event.tint = 0x9040_60FF,
            _ => {}
        }
    }
}
