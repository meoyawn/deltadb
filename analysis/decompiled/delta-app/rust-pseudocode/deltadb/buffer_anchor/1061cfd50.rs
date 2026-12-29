// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::buffer_anchor::BufferAnchor>::encode_link_fragment
// Address: 0x1061cfd50; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB2_12BufferAnchor20encode_link_fragment(mut a0: *mut i64)
{
  let mut v1: i64; // stack - 0x48 | x21
  let mut v2: i64; // stack - 0x40 | x20
  let mut v3: i64; // d0 | stack - 0x48 | x21
  let mut v4: i64; // q0 | stack - 0x40 | x20
  let mut v5: i64; // stack - 0x38 | x8
  
  __RNvMNtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB2_12BufferAnchor16encode_versioned(&mut v3);
  v2 = v4;
  v1 = v3;
  if v3 != -1 {
    __RINvNvNtNtCsfbAOClE9wf8_6base646engine6Engine6encode5innerNtNtB6_15general_purpose14GeneralPurposeECs3D23YHuNlAj_7deltadb(&mut v3,0x1092172e5 as *mut u8,v4,v5);
    if v1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
    }
    *a0 = v3;
    a0[1] = v4;
    a0[2] = v5;
    return;
  }
  *a0 = -1;
  a0[1] = v4;
  return;
}
