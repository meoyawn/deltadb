// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::ContextUsage>::tooltip_description
// Address: 0x102647760; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsm_Cs8IpwkmZUuEM_11thread_viewNtB5_12ContextUsage19tooltip_description(mut a0: *mut u64, mut a1: *mut struct_106)
{
  let mut v1: u8; // stack - 0x31
  let mut v2: *mut u8; // stack - 0x30 | x10
  let mut v3: *mut struct_16; // x0
  let mut v4: u32; // w9
  let mut v5: f32; // s0
  let mut v6: f32; // s0
  let mut v7: *mut *const (); // stack - 0x28
  
  if (*a1).field_0x8 == 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x19,1) as *mut struct_16;
    if v3 != core::ptr::null_mut__ {
      (*v3).field_0x0 = dat_107e3362f;
      (*v3).field_0x8 = CONCAT71(dat_107e33638,dat_107e33637);
      *((&mut (*v3).field_0x8 as i64 + 1) as *mut u64) = CONCAT17(dat_107e3363f,dat_107e33638);
      *((&mut v3[1].field_0x0 as i64 + 1) as *mut u64) = dat_107e33640;
      *a0 = 0x19;
      a0[1] = v3 as u64;
      a0[2] = 0x19;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x19); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v5 = (*a1).field_0x0 as f32 / (*a1).field_0x8 as f32;
  v6 = 1.0;
  if v5 <= 1.0 {
    v6 = v5;
  }
  v4 = ((v6 * 100.0) as i32) as u32;
  if 0xff <= v4 {
    v4 = 0xff;
  }
  v1 = v4 as u8;
  if (*a1).field_0x10 & 1 != 0 {
    v2 = &mut v1;
    v7 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x109397b4f,&mut v2);
    return;
  }
  v2 = &mut v1;
  v7 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x109397b1a,&mut v2);
  return;
}
