#[path = "../../../../src/synthesis/inference/ops/attention.rs"]
pub mod attention;
#[path = "../../../../src/synthesis/inference/ops/attention_relative.rs"]
pub mod attention_relative;
#[path = "../../../../src/synthesis/inference/ops/bidirectional.rs"]
pub mod bidirectional;
#[path = "../../../../src/synthesis/inference/ops/conditional.rs"]
pub mod conditional;
#[path = "../../../../src/synthesis/inference/ops/embedding.rs"]
pub mod embedding;
pub mod gated;
#[path = "../../../../src/synthesis/inference/ops/normalization.rs"]
pub mod normalization;
#[path = "../../../../src/synthesis/inference/ops/parameterized.rs"]
pub mod parameterized;
pub mod range_normalizer;
pub mod rms_normalization;
#[path = "../../../../src/synthesis/inference/ops/sampler_network.rs"]
pub mod sampler_network;
#[path = "../../../../src/synthesis/inference/ops/softmax.rs"]
pub mod softmax;
#[path = "../../../../src/synthesis/inference/ops/standard_normalizer.rs"]
pub mod standard_normalizer;

pub const SEQUENTIAL_TYPE_ID: [u8; 16] = [
    0x04, 0x5b, 0x53, 0x99, 0x7f, 0x84, 0xd4, 0xb0, 0x94, 0x02, 0xe5, 0xe4, 0x7b, 0xb9, 0x59, 0xcd,
];

pub const MODULE_LIST_TYPE_ID: [u8; 16] = [
    0x48, 0xe2, 0xd2, 0x83, 0xee, 0xc6, 0x08, 0x1c, 0xb5, 0x6f, 0x7f, 0xb7, 0x9b, 0x51, 0xb9, 0xc3,
];
