// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::default_settings_document
// Address: 0x104a5e7d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings25default_settings_document(mut a0: *mut u64)
{
  let mut v1: i64; // q1 | stack - 0x140 | x0
  let mut v2: u64; // stack - 0xe8
  let mut v3: [u8; 8]; // stack - 0x80
  let mut v4: u64; // d1 | stack - 0x178
  let mut v5: u64; // d0 | stack - 0x130 | stack - 0xe8
  let mut v6: [u8; 16]; // q0 | ram 0x10774e700 | stack - 0xd0
  let mut v7: *mut struct_12; // x0 | x20
  let mut v8: u64; // x0
  let mut v9: [u8; 16]; // x1:x0
  let mut v10: u64; // q1 | stack - 0x170
  let mut v11: u64; // d0 | stack - 0x168
  let mut v12: [u8; 16]; // d0 | q0 | ram 0x109874ff8 | stack - 0x160
  let mut v13: [u8; 16]; // d1 | q0 | q1 | ram 0x109875008 | stack - 0x150
  let mut v14: i64; // stack - 0x138 | x1 | x8
  let mut v15: *mut u32; // q0 | stack - 0x128 | stack - 0xe0
  let mut v16: u64; // d1 | stack - 0x120 | stack - 0x68 | stack - 0xd8 | x8
  let mut v17: u64; // q1 | stack - 0x118 | stack - 0x60
  let mut v18: [u8; 16]; // q0 | stack - 0x110 | stack - 0x58
  let mut v19: [u8; 16]; // q1 | stack - 0x100 | stack - 0x48
  let mut v20: u64; // stack - 0x38 | stack - 0xf0 | x8
  let mut v21: *mut u32; // stack - 0xe0 | x0
  let mut v22: u64; // stack - 0xd8 | x8
  let mut v23: u64; // stack - 0xc0
  let mut v24: i64; // d0 | stack - 0x130 | stack - 0x78 | x8
  let mut v25: u64; // d1 | stack - 0x68
  let mut v26: u64; // q1 | stack - 0x60
  let mut v27: [u8; 16]; // q0 | stack - 0x58
  let mut v28: [u8; 16]; // q1 | stack - 0x48
  let mut v29: u64; // stack - 0x38 | x8
  
  v7 = (*dat_1099fcff8)() as *mut struct_12;
  if (*v7).field_0x10 != 0x1 { // branch-flip
    v9 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v14 = SUB168(v9,8);
    v1 = SUB168(v9,0);
    (*v7).field_0x8 = v14;
    (*v7).field_0x10 = 1;
  }
  else {
    v1 = (*v7).field_0x0;
    v14 = (*v7).field_0x8;
  }
  (*v7).field_0x0 = v1 + 1;
  v4 = 0;
  v10 = 8;
  v11 = 0;
  v12._0_16_ = dat_109874ff8;
  v13._0_16_ = dat_109875008;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
  if v21 != core::ptr::null_mut__ {
    *((v21 as i64 + 3) as *mut u32) = 0x6e6f6973;
    *v21 = 0x73726576;
    v2 = 7;
    v22 = 7;
    v6._0_16_ = dat_10774e700;
    v23 = 1;
    v8 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut v1,&mut v2);
    v5 = v2;
    v15 = v21;
    v16 = v22;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCse8sEpx4w0MC_14delta_settings(v3,&mut v4,v8,&mut v5,v6);
    v16 = v25;
    v17 = v26;
    v18._0_16_ = v27._0_16_;
    v19._0_16_ = v28._0_16_;
    v20 = v29;
    if v24 != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v5);
    }
    a0[4] = v12._8_8_;
    a0[5] = v13._0_8_;
    a0[6] = v13._8_8_;
    a0[7] = v1;
    a0[8] = v14;
    *a0 = v4;
    a0[1] = v10;
    a0[2] = v11;
    a0[3] = v12._0_8_;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,7); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
