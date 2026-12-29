// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_headless::RunMetrics>::record_model_request
// Address: 0x10192a77c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_CsltTK35yF6pL_14delta_headlessNtB5_10RunMetrics20record_model_request(mut a0: *mut struct_60, mut a1: *mut struct_59)
{
  let mut v1: u64; // x8 | x9
  let mut v2: u64; // x10 | x8
  let mut v3: u64; // x10 | x9
  let mut v4: i64; // x1
  let mut v5: [u8; 16]; // d1 | q0 | q1
  let mut v6: u64; // q0 | x8
  
  v1 = (*a0).field_0x38 + 1;
  if (*a0).field_0x38 == 0xffffffffffffffff {
    v1 = 0xffffffffffffffff;
  }
  (*a0).field_0x38 = v1;
  v3 = (*a1).field_0x58;
  v1 = (*a0).field_0x0 + (*a1).field_0x50;
  if CARRY8((*a0).field_0x0,(*a1).field_0x50) {
    v1 = 0xffffffffffffffff;
  }
  (*a0).field_0x0 = v1;
  v5._0_8_ = a1[1].field_0x0;
  v5._8_8_ = a1[1].field_0x8;
  v5._0_16_ = NEON_uqadd(*&mut (*a0).field_0x8,v5._0_16_,8);
  *&mut (*a0).field_0x8 = v5._0_16_;
  v2 = (*a0).field_0x18 + v3;
  if CARRY8((*a0).field_0x18,v3) {
    v2 = 0xffffffffffffffff;
  }
  v6 = SUB168(v5._0_16_,8);
  v3 = v1 + SUB168(v5._0_16_,0);
  if CARRY8(v1,SUB168(v5._0_16_,0)) {
    v3 = 0xffffffffffffffff;
  }
  v1 = v3 + v6;
  if CARRY8(v3,v6) {
    v1 = 0xffffffffffffffff;
  }
  (*a0).field_0x18 = v2;
  (*a0).field_0x20 = v1;
  v3 = v1 + v2;
  if CARRY8(v1,v2) {
    v3 = 0xffffffffffffffff;
  }
  (*a0).field_0x28 = v3;
  if v1 != 0 { // branch-flip
    *((*a0).field_0x30 as *mut f64) = v6 as f64 / v1 as f64;
    v4 = (*a1).field_0x0;
  }
  else {
    *((*a0).field_0x30 as *mut u64) = 0;
    v4 = (*a1).field_0x0;
  }
  if v4 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x8,v4,1);
  }
  if (*a1).field_0x18 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x20,(*a1).field_0x18,1);
  }
  if (*a1).field_0x30 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x38,(*a1).field_0x30,1); // tail-call
    return;
  }
  return;
}
