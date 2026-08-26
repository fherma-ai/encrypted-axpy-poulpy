//! a·x + y over Poulpy's CKKS: one plaintext multiplication, one addition.
//!
//! The scalar is public and never encrypted — it rides in as a plaintext
//! vector and costs one rescale. The scheme is approximate; the answer is
//! not: values are bounded well inside the scale, and decoding rounds back
//! to the exact i16.
use poulpy_ckks::api::{CKKSAddOps, CKKSMulOps};
use poulpy_ckks::test_suite::helpers::alloc_ct;
use poulpy_hal::api::ScratchOwnedBorrow;

use crate::envelope::{Ct, Env, Pt, PtOut};
use crate::fherma::{Inputs, Outputs, Point, Tensor};

#[derive(Default)]
pub struct State {}

pub fn init(p: &Point, env: &mut Env) -> State {
    let _ = (p, env);
    State::default()
}

pub fn encoding(env: &mut Env, inp: &Inputs) -> Vec<Pt> {
    // One packing per secret argument, slot i holding element i.
    let x: Vec<f64> = inp.x.data.iter().map(|v| *v as f64).collect();
    let y: Vec<f64> = inp.y.data.iter().map(|v| *v as f64).collect();
    vec![env.encode_reals(&x), env.encode_reals(&y)]
}

pub fn run(state: &mut State, env: &mut Env, cts: Vec<Ct>, a: i16) -> Vec<Ct> {
    let _ = state;
    // The public scalar, broadcast across every slot as a plaintext.
    let broadcast = vec![a as f64; env.slots()];
    let scalar = env.encode_reals(&broadcast);
    let mut product = alloc_ct(&env.params, &env.module, env.params.k);
    env.module
        .ckks_mul_pt_vec_into(&mut product, &cts[0], &scalar, &mut env.scratch.borrow())
        .expect("a times x");
    let mut out = alloc_ct(&env.params, &env.module, env.params.k);
    env.module
        .ckks_add_into(&mut out, &product, &cts[1], &mut env.scratch.borrow())
        .expect("plus y");
    vec![out]
}

pub fn decoding(p: &Point, env: &mut Env, pts: Vec<PtOut>, a: i16) -> Outputs {
    let _ = a;
    let values = env.decode_reals(&pts[0], p.N as usize);
    Outputs {
        r: Tensor {
            shape: vec![p.N as i64],
            data: values.iter().map(|v| v.round() as i16).collect(),
        },
    }
}

pub fn free(state: State) {
    drop(state);
}
