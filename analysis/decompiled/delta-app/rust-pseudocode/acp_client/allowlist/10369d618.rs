// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::allowlist::AgentDefinition>::from_registry
// Address: 0x10369d618; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client9allowlistNtB2_15AgentDefinition13from_registry(mut a0: *mut [u8; 16], mut a1: *mut struct_143) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x80 | stack - 0xc8 | x8
  let mut v2: [u8; 16]; // q0 | stack - 0xa0
  let mut v3: *mut *const (); // stack - 0xc0 | x21
  let mut v4: *mut (); // stack - 0x50 | x22
  let mut v5: [u8; 32]; // stack - 0xf0
  let mut v6: i64; // d1 | stack - 0xc8 | x8
  let mut v7: i64; // d0 | q1 | stack - 0x58 | stack - 0x68 | x1
  let mut v8: u64; // d2 | stack - 0x98
  let mut v9: *mut (); // x0
  let mut v10: i64; // x1 | x20
  let mut v11: u64; // x2
  let mut v12: *mut u64; // x21
  let mut v13: *mut (); // stack - 0xa8 | stack - 0xd0 | x8
  let mut v14: *mut *const (); // d0 | q1 | stack - 0xc0 | x21
  let mut v15: *mut i64; // d0 | q0 | stack - 0xb8 | x22
  let mut v16: *mut *const (); // q0 | stack - 0xb0
  let mut v17: *mut (); // stack - 0x50 | stack - 0xa8 | x8
  let mut v18: u64; // stack - 0x48 | stack - 0xa0 | x8
  let mut v19: u64; // q2 | stack - 0x90
  let mut v20: u64; // stack - 0x88 | x8
  let mut v21: [u8; 16]; // d0 | d1 | q1 | stack - 0x58 | stack - 0x68 | stack - 0x70
  let mut v22: *mut (); // q0 | stack - 0x50 | stack - 0x60 | stack - 0xa8 | x8 | x9
  let mut v23: *mut (); // q0 | stack - 0x50 | stack - 0x60 | x22 | x9
  let mut v24: u64; // stack - 0x48 | x8
  
  if ((*a1).field_0x10 != 10 || (*(*a1).field_0x8 != 0x612d656475616c63 || *(&mut (*a1).field_0x8[1] as *mut i16) != 0x7063)) {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a1);
    *(&mut a0[1][8] as *mut *mut *const ()) = v14;
    *(a0[2] as *mut *mut i64) = v15;
    *(a0[1] as *mut i64) = v6;
    *a0 = dat_107eb7a80;
  }
  else {
    __RNvMCsc1a2TbFOje5_6semverNtB2_7Version5parse(&mut v6,(*a1).field_0x38,(*a1).field_0x40);
    if v6 != 0 { // branch-flip
      v1._8_8_ = v14 as u64;
      v1._0_8_ = v6;
      v21._8_8_ = v16 as u64;
      v21._0_8_ = v15 as u64;
      v22 = v17;
      v13 = v17;
      if (*a1).field_0xf0 != -1 { // branch-flip
        v6 = 0x1096f5710;
        v14 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCslNuI3ivjBNK_10acp_client;
        v16 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v15 = &mut (*a1).field_0x30;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v7,0x1093b19e5,&mut v6);
        v11 = (*a1).field_0x100;
        if (v11 == v24 && (v4 = v23, v9 = (*a1).field_0xf8 as *mut (), memcmp(v9,v23,v11) == 0)) {
          memcpy(a0,a1,0x138);
          a0[0x14] = v1._0_16_;
          a0[0x15] = v21._0_16_;
          *(a0[0x16] as *mut *mut ()) = v22;
          *(&mut a0[0x13][8] as *mut u64) = 0x1096f5700;
          if v7 == 0 {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v7,1);
          return;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a1);
        v17 = v23;
        v16 = v7 as *mut *const ();
        v18 = v24;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,&mut (*a1).field_0xf0);
        *(&mut a0[1][8] as *mut *mut i64) = v15;
        *(a0[2] as *mut *mut *const ()) = v16;
        v2._8_8_ = v18;
        v2._0_8_ = v17 as u64;
        *(&mut a0[2][8] as *mut [u8; 16]) = v2._0_16_;
        *(&mut a0[3][8] as *mut u64) = v8;
        *(a0[4] as *mut u64) = v19;
        *(&mut a0[4][8] as *mut u64) = v20;
        *(&mut (*a0)[8] as *mut i64) = v6;
        *(a0[1] as *mut *mut *const ()) = v14;
        *(*a0 as *mut u64) = 0xffffffffffffffff;
      }
      else {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a1);
        *(&mut a0[1][8] as *mut *mut *const ()) = v14;
        *(a0[2] as *mut *mut i64) = v15;
        *(a0[1] as *mut i64) = v6;
        *a0 = dat_107eb7a90;
      }
      __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5);
      __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5 as u64 | 8);
    }
    else {
      v3 = v14;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,a1);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v7,&mut (*a1).field_0x30);
      v22 = v23;
      v21._8_8_ = v7;
      a0[1] = v1._0_16_;
      *(a0[2] as *mut u64) = v21._0_8_;
      *(&mut a0[2][8] as *mut i64) = v7;
      *(a0[3] as *mut *mut ()) = v23;
      *(&mut a0[3][8] as *mut u64) = v24;
      *(a0[4] as *mut *mut *const ()) = v3;
      *(*a0 as *mut u64) = dat_106fe7080;
      *(&mut (*a0)[8] as *mut u64) = dat_106fe7088;
    }
  }
  if (*a1).field_0x0 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x8,(*a1).field_0x0,1);
  }
  if (*a1).field_0x18 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x20,(*a1).field_0x18,1);
  }
  if (*a1).field_0x30 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x38,(*a1).field_0x30,1);
  }
  if (*a1).field_0x48 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x50,(*a1).field_0x48,1);
  }
  v10 = (*a1).field_0x78;
  if (v10 != -1 && (v10 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x80,v10,1);
  }
  v10 = (*a1).field_0x90;
  if (v10 != -1 && (v10 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x98,v10,1);
  }
  v10 = (*a1).field_0x70;
  if v10 != 0 {
    v12 = ((*a1).field_0x68 + 8) as *mut u64;
    loop {
      if v12[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v12,v12[-1],1);
      }
      v12 = &mut v12[3];
      v10 -= 1;
      if !(v10 != 0) {
        break;
      }
    }
  }
  if (*a1).field_0x60 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x68,(*a1).field_0x60 * 0x18,8);
  }
  v10 = (*a1).field_0xa8;
  if v10 != -1 && v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0xb0,v10,1);
  }
  v10 = (*a1).field_0xc0;
  if (v10 != -1 && (v10 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0xc8,v10,1);
  }
  v10 = (*a1).field_0xd8;
  if (v10 != -1 && (v10 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0xe0,v10,1);
  }
  v10 = (*a1).field_0xf0;
  if v10 == -1 {
    return;
  }
  if v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0xf8,v10,1);
  }
  v10 = (*a1).field_0x118;
  if v10 != 0 {
    v12 = ((*a1).field_0x110 + 8) as *mut u64;
    loop {
      if v12[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v12,v12[-1],1);
      }
      v12 = &mut v12[3];
      v10 -= 1;
      if !(v10 != 0) {
        break;
      }
    }
  }
  if (*a1).field_0x108 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x110,(*a1).field_0x108 * 0x18,8);
  }
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringB14_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut a1[1]);
  return;
}
