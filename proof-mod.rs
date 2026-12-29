//! In-game proof for horizon-rust/horizon#31203: a 30-joint chain, too deep for `keep_model`,
//! kept with `keep_model_parts` and drawn in place of every pig.
use mod_api::prelude::*;
use mod_api::{
    BlockEntityDrawContext, ClientHost, ClientTickPostEvent, CubeListBuilder, EntityRenderState,
    EntityRenderer, Hooks, Identifier, KeptModel, KeptModelPart, LayerDefinition, MeshDefinition,
    ModelPart, PartOverride, PartPose, RegisterEntityRenderersEvent, RegistrationContext,
};
use std::sync::{Arc, OnceLock};

const JOINTS: u32 = 30;
static MODEL: OnceLock<KeptModel> = OnceLock::new();

/// A column of `JOINTS` boxes, each the named child of the one below it.
fn chain() -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(
        root,
        "box",
        CubeListBuilder::create().add_box([-3.0, 0.0, -3.0], [6.0, 4.0, 6.0]),
        PartPose::ZERO,
    );
    let baked = LayerDefinition::create(mesh, 16, 16).bake_root();
    let faces = baked.get_child("box").unwrap().polygons.clone();
    let mut tree = ModelPart::new(faces.clone(), vec![], PartPose::offset(0.0, 5.0, 0.0));
    for n in 1..JOINTS {
        let pose = if n + 1 == JOINTS {
            PartPose::ZERO
        } else {
            PartPose::offset(0.0, 5.0, 0.0)
        };
        tree = ModelPart::new(faces.clone(), vec![(format!("joint{n}"), tree)], pose);
    }
    tree
}

struct Chain;
impl EntityRenderer for Chain {
    fn submit(
        &self,
        _: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(model) = MODEL.get() else {
            return Ok(());
        };
        // Bend every joint a little, by its index: the column curls into an arc.
        let bend: Vec<_> = (1..JOINTS)
            .map(|i| {
                let mut pose = PartPose::offset(0.0, 5.0, 0.0);
                pose.z_rot = 0.11;
                PartOverride::new(i, pose, true)
            })
            .collect();
        draw.kept_model(*model, &bend, "block/gold_block", 0xFFFFFF);
        Ok(())
    }
}

#[derive(Default)]
struct Proof;

#[mod_api::horizon_mod]
impl Hooks for Proof {
    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        event.renderers.register("minecraft:pig".into(), Arc::new(Chain));
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if MODEL.get().is_some() {
            return;
        }
        let tree = chain();
        let id = Identifier::parse("proof_31203:chain").unwrap();
        if MODEL.get().is_none() {
            log::warn!("PROOF calling keep_model with the same tree");
            let old = Identifier::parse("proof_31203:nested").unwrap();
            static TRIED: OnceLock<()> = OnceLock::new();
            if TRIED.set(()).is_ok() {
                log::warn!("PROOF keep_model: {:?}", host.keep_model(&old, &tree));
                return;
            }
        }
        match host.keep_model_parts(&id, &KeptModelPart::from_tree(&tree)) {
            Ok(model) => {
                log::warn!("PROOF keep_model_parts: {} parts kept", model.parts);
                let _ = MODEL.set(model);
            }
            Err(e) => log::warn!("PROOF keep_model_parts refused: {e}"),
        }
    }
}
