// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::upload_state_label
// Address: 0x100c624a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8hsSsqM5tuH_9delta_app18upload_state_label(mut a0: *mut u64, mut a1: *mut struct_42)
{
  let mut v1: u64; // d0 | stack - 0x38
  let mut v2: u64; // x0
  let mut v3: u64; // x1
  let mut v4: i64; // x8 | x9
  let mut v5: u64; // q0 | stack - 0x30
  let mut v6: u64; // stack - 0x28 | x8
  
  v4 = (*a1).field_0x0 - 10;
  if (*a1).field_0x0 <= 9 {
    v4 = 7;
  }
  if 4 <= v4 { // branch-flip
    if ((v4 - 6) as u64) <= 1 {
      *(a0 as *mut u8) = 0xff;
      return;
    }
    if v4 != 4 { // branch-flip
      if (*a1).field_0x8 != 0xffffffffffffffff {
        __RNvNtCs5yj3heXl1W2_12delta_common11thread_view27history_load_progress_label(&mut v1,&mut (*a1).field_0x8);
        /* kuna: unstructured goto to label_100c6257c */ panic!("kuna: unstructured goto to label_100c6257c");
      }
// label_100c62568:
      v2 = 0x10780957e;
      v3 = 10;
    }
    else {
      v2 = 0x10780956c;
      v3 = 0x12;
    }
  }
  else if 2 <= ((v4 - 2) as u64) { // branch-flip
    if v4 == 0 {
      /* kuna: unstructured goto to label_100c62568 */ panic!("kuna: unstructured goto to label_100c62568");
    }
    v2 = 0x107809547;
    v3 = 0x19;
  }
  else {
    v2 = 0x107809560;
    v3 = 0xc;
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v1,v2,v3);
// label_100c6257c:
  *a0 = v1;
  a0[1] = v5;
  a0[2] = v6;
  return;
}
