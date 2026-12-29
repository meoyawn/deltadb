// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::buffer_anchor::BufferAnchor>::decode_link_fragment
// Address: 0x1061cfcb4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB2_12BufferAnchor20decode_link_fragment(mut a0: *mut struct_8, mut a1: u64, mut a2: u64) // return-dupe
{
  let mut v1: i64; // stack - 0x40 | stack - 0x48 | x20 | x21
  let mut v2: i64; // stack - 0x38 | stack - 0x40 | x1 | x21
  let mut v3: u64; // stack - 0x38 | x1
  
  __RINvNvNtNtCsfbAOClE9wf8_6base646engine6Engine6decode5innerNtNtB6_15general_purpose14GeneralPurposeECs3D23YHuNlAj_7deltadb(&mut v1,0x1092172e5 as *mut u8,a1,a2);
  if v1 == -1 {
    v1 = v2;
    v2 = v3;
    (*a0).field_0x8 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsfbAOClE9wf8_6base646decode11DecodeErrorE4fromCs3D23YHuNlAj_7deltadb(&mut v1);
    (*a0).field_0x0 = 0xff;
    return;
  }
  __RNvMNtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB2_12BufferAnchor16decode_versioned(a0,v2,v3);
  if v1 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1); // tail-call
  return;
}
