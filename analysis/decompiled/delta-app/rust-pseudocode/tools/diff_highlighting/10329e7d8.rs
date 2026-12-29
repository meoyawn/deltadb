// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::diff_highlighting::highlight_block
// Address: 0x10329e7d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools17diff_highlighting15highlight_block(mut a0: *mut struct_16, mut a1: *mut i64) // return-dupe
{
  let mut v1: u64; // stack - 0x50 | x12 | x8
  let mut v2: *mut u64; // stack - 0x40 | stack - 0x48 | x10
  let mut v3: *mut u64; // stack - 0x40 | stack - 0x48 | x10
  let mut v4: i64; // stack - 0x38 | x11
  let mut v5: *mut u64; // stack - 0x30 | x9
  let mut v6: *mut u8; // sp | stack - 0x28 | x9
  
  if a1[2] != 0 {
    v6 = &mut v1;
    v4 = *a1;
    v2 = a1[1] as *mut u64;
    v1 = *v2;
    v5 = &mut v2[a1[2] * 4];
    v3 = v2;
    __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB4_9into_iter8IntoIterTjINtB4_3VecTINtNtNtB1f_3ops5range5RangemENtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameEEEENCNvNtCsjRfj4QlNGuc_5tools17diff_highlighting15highlight_block0ETmB2n_EEB43_(&mut (*a0).field_0x8,&mut v2);
    (*a0).field_0x0 = v1;
    return;
  }
  (*a0).field_0x8 = 0xffffffffffffffff;
  if *a1 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],*a1 << 5,8); // tail-call
  return;
}
