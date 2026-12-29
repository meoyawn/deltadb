// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_model_providers::empty_model_list
// Address: 0x102d078d0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list()
{
  let mut v1: [u8; 16]; // q1 | ram 0x109669470 | stack - 0x30 | stack - 0x80
  let mut v2: *mut struct_12; // x0 | x20
  let mut v3: *mut struct_67; // x0
  let mut v4: i64; // x0 | x19
  let mut v5: i64; // x1 | x20
  let mut v6: [u8; 16]; // q0 | ram 0x109669460 | stack - 0x40 | stack - 0x70 | x1:x0
  let mut v7: u64; // d0 | stack - 0x80
  let mut v8: u64; // q0 | stack - 0x78 | x8
  let mut v9: u64; // d1 | stack - 0x70
  let mut v10: u64; // q1 | stack - 0x68
  let mut v11: u64; // d0 | stack - 0x57
  let mut v12: u64; // q0 | stack - 0x4f
  let mut v13: [u8; 7]; // stack - 0x47
  let mut v14: u8; // stack - 0x40
  let mut v15: u64; // q1 | stack - 0x3f
  let mut v16: [u8; 7]; // stack - 0x37
  let mut v17: u8; // stack - 0x30
  
  v2 = (*dat_1099fcff8)() as *mut struct_12;
  if (*v2).field_0x10 != 0x1 { // branch-flip
    v6 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v5 = SUB168(v6,8);
    v4 = SUB168(v6,0);
    (*v2).field_0x8 = v5;
    (*v2).field_0x10 = 1;
  }
  else {
    v4 = (*v2).field_0x0;
    v5 = (*v2).field_0x8;
  }
  (*v2).field_0x0 = v4 + 1;
  v1 = dat_109669470;
  v6 = dat_109669460;
  v16 = SUB167(dat_109669460,9);
  v15 = SUB168(dat_109669460,1);
  v14 = SUB161(dat_109669460,0);
  v17 = SUB161(dat_109669470,0);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut struct_67;
  if v3 != core::ptr::null_mut__ {
    (*v3).field_0x0 = 1;
    (*v3).field_0x8 = 1;
    (*v3).field_0x10 = 0;
    (*v3).field_0x18 = 8;
    (*v3).field_0x20 = 0;
    v7 = SUB168(v1,0);
    v8 = SUB168(v1,8);
    v9 = SUB168(v6,0);
    v10 = SUB168(v6,8);
    (*v3).field_0x28 = v9;
    (*v3).field_0x30 = v10;
    (*v3).field_0x38 = v7;
    (*v3).field_0x40 = v8;
    (*v3).field_0x48 = v4;
    (*v3).field_0x50 = v5;
    (*v3).field_0x58 = 0xffffffffffffffff;
    (*v3).field_0x70 = 0xffffffffffffffff;
    (*v3).field_0x88 = 0xffffffffffffffff;
    (*v3).field_0xa0 = 0xffffffffffffffff;
    (*v3).field_0xb8 = 0xff;
    (*v3).field_0xd0 = 0xff;
    (*v3).field_0xe8 = 0xff;
    (*v3).field_0x100 = 0xff;
    *((*v3).field_0x101 as *mut u64) = v11;
    *(&mut (*v3).field_0x101[8] as *mut u64) = v12;
    *(&mut (*v3).field_0x101[0x10] as *mut u64) = CONCAT17(v14,v13);
    *(&mut (*v3).field_0x101[0x18] as *mut u64) = v15;
    *(&mut (*v3).field_0x101[0x20] as *mut u64) = CONCAT17(v17,v16);
    *(&mut (*v3).field_0x101[0x28] as *mut i64) = SUB168(v1,1);
    (*v3).field_0x130 = v8;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
