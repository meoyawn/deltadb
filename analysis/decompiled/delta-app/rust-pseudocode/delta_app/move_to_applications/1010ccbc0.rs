// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::move_to_applications::init
// Address: 0x1010ccbc0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app20move_to_applications4init(mut a0: u64)
{
  let mut v1: u64; // stack - 0x60 | x20
  let mut v2: u64; // stack - 0x58 | x21
  let mut v3: u64; // stack - 0x58 | x23
  let mut v4: u64; // stack - 0x50 | x22
  let mut v5: [u8; 16]; // q0 | ram 0x107bbbbc8 | stack - 0x60 | x1 | x20 | x21 | x23
  let mut v6: u64; // x0 | x24
  let mut v7: *mut u64; // x0
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: u64; // stack - 0x50 | x22 | x3
  
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App8app_path(v5);
  v1 = v5._0_8_;
  if v5._0_8_ == -1 {
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v5[8]);
    return;
  }
  v4 = v9;
  v2 = v5._8_8_;
  v6 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path12__starts_with(v5._8_8_,v9,0x107bbee3a,8);
  if v6 & 1 == 0 {
    __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(v5,v2,v4);
    v3 = v5._8_8_;
    v6 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(0x107bbee42,0x12,v5._8_8_,v9);
    if 1 <= (v5._0_8_ as i64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v5._0_8_,1);
    }
    if v6 & 1 == 0 {
      if v1 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u64;
  if v7 != core::ptr::null_mut__ {
    *v7 = 0;
    v7[1] = v1;
    v7[2] = v2;
    v7[3] = v4;
    v5._0_16_ = dat_107bbbbc8;
    v8 = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App19new_entity_observer(a0,v5,v7,0x10957d0f0);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v8,0),SUB168(v8,8));
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
