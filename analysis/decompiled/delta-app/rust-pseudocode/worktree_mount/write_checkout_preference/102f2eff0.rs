// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::write_checkout_preference
// Address: 0x102f2eff0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount25write_checkout_preference(mut a0: u64, mut a1: *mut (), mut a2: *mut struct_16, mut a3: u32) -> u64
{
  let mut v1: u64; // d0 | ram 0x106fe7200 | stack - 0x70
  let mut v2: [*mut i64; 2]; // stack - 0x40 | x8
  let mut v3: *mut u64; // x0 | x21
  let mut v4: i64; // x9
  let mut v5: u64; // q0 | x1 | x19
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: u64; // q0 | ram 0x106fe7208 | stack - 0x68
  let mut v8: *mut u64; // stack - 0x60 | x0 | x21
  let mut v9: [u8; 16]; // q0 | ram 0x10776b700 | stack - 0x58 | x8
  let mut v10: u64; // stack - 0x48 | x1 | x21 | x3 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut u64;
  if v3 != core::ptr::null_mut__ {
    v5 = (*a2).field_0x8;
    *v3 = (*a2).field_0x0;
    v3[1] = v5;
    v1 = dat_106fe7200;
    v7 = dat_106fe7208;
    v8 = v3;
    v9._0_16_ = dat_10776b700;
    v10 = a3 as u64;
    v6 = (**((a1 as i64 + 0x40) as *mut *mut *const ()))(a0,_INSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x81,&mut v1,2);
    v5 = SUB168(v6,8);
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,0x10,1);
    if 3 <= (v9._8_8_ as u64) {
      if (v9._8_8_ != 3 && (v10 == 0xffffffffffffffff)) {
        v4 = *v2[0];
        *v2[0] = v4 + -1;
        if v4 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v2);
        }
      }
      else if v10 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[0],v10,1);
      }
    }
    if SUB168(v6,0) & 1 == 0 {
      v5 = 0;
    }
    return v5;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
