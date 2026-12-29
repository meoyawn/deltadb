// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::worktree_file_assets::WorktreeFileAssets>::new
// Address: 0x1005ba65c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app20worktree_file_assetsNtB2_18WorktreeFileAssets3new(mut a0: *mut struct_46, mut a1: *mut u64, mut a2: *mut u64, mut a3: u64, mut a4: u64, mut a5: u64, mut a6: u64)
{
  let mut v1: i64; // x1 | x23
  let mut v2: *mut (); // x0 | x26 | x8
  let mut v3: [u8; 16]; // q2 | ram 0x109519ef0 | stack - 0xa0
  let mut v4: u64; // d0 | stack - 0x78
  let mut v5: *mut (); // x0 | x25
  let mut v6: *mut [u8; 16]; // x0 | x26
  let mut v7: *mut u64; // x0
  let mut v8: u64; // d0 | q0 | x27 | x8
  let mut v9: [u8; 16]; // d0 | q0
  let mut v10: u64; // d2 | q0
  let mut v11: u64; // d1 | q1
  let mut v12: u64; // q1
  let mut v13: u64; // d2 | q2
  let mut v14: u64; // q2
  let mut v15: [u8; 16]; // q1 | ram 0x109519ee0 | stack - 0x90 | x1:x0
  let mut v16: u64; // d0 | stack - 0xa0
  let mut v17: u64; // q0 | stack - 0x98
  let mut v18: u64; // d1 | stack - 0x90
  let mut v19: u64; // q1 | stack - 0x88
  let mut v20: u64; // q0 | stack - 0x70
  let mut v21: u64; // stack - 0x68 | x8
  
  v15 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(a5,a6);
  if SUB168(v15,0) != 0 { // branch-flip
    __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(&mut v4,SUB168(v15,0),SUB168(v15,8));
  }
  else {
    v4 = 0;
    v20 = 1;
    v21 = 0;
  }
  v15 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_stem(a5,a6);
  v5 = SUB168(v15,0);
  v1 = 5;
  if v5 != core::ptr::null_mut__ {
    v1 = SUB168(v15,8);
  }
  v2 = 0x107753e32 as *mut ();
  if v5 != core::ptr::null_mut__ {
    v2 = v5;
  }
  if 0 <= v1 {
    /* kuna: unstructured goto to label_1005ba6f8 */ panic!("kuna: unstructured goto to label_1005ba6f8");
  }
  v8 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v8,v1);
// label_1005ba6f8:
    if v1 == 0 {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = 1;
    v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v1,1) as *mut ();
    if v5 != core::ptr::null_mut__ {
      memcpy(v5,v2,v1);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
      v15 = dat_109519ee0;
      v3 = dat_109519ef0;
// label_1005ba834:
      if v6 != core::ptr::null_mut__ { // branch-flip
        dat_109519ee0 = v15;
        dat_109519ef0 = v3;
        v9._8_8_ = 1;
        v9._0_8_ = 1;
        *v6 = v9._0_16_;
        v6[1] = v15;
        v6[2] = v3;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut u64;
        if v7 != core::ptr::null_mut__ {
          *v7 = 1;
          v7[1] = 1;
          v7[2] = 0;
          v7[3] = v6 as u64;
          v7[4] = 0;
          v16 = SUB168(v3,0);
          v17 = SUB168(v3,8);
          v18 = SUB168(v15,0);
          v19 = SUB168(v15,8);
          v7[5] = v18;
          v7[6] = v19;
          v7[7] = v16;
          v7[8] = v17;
          v7[10] = 0;
          v7[0xb] = 0;
          v7[9] = 0;
          (*a0).field_0x60 = a1[6];
          v11 = a1[3];
          v8 = a1[4];
          v10 = a1[5];
          (*a0).field_0x40 = a1[2];
          (*a0).field_0x48 = v11;
          (*a0).field_0x50 = v8;
          (*a0).field_0x58 = v10;
          v8 = a1[1];
          (*a0).field_0x30 = *a1;
          (*a0).field_0x38 = v8;
          v11 = a2[4];
          v12 = a2[5];
          v8 = a2[7];
          (*a0).field_0x98 = a2[6];
          (*a0).field_0xa0 = v8;
          v8 = a2[9];
          v10 = a2[10];
          v13 = a2[0xb];
          (*a0).field_0xa8 = a2[8];
          (*a0).field_0xb0 = v8;
          (*a0).field_0xb8 = v10;
          (*a0).field_0xc0 = v13;
          v8 = a2[0xc];
          v10 = a2[1];
          v13 = a2[2];
          v14 = a2[3];
          (*a0).field_0x68 = *a2;
          (*a0).field_0x70 = v10;
          (*a0).field_0x78 = v13;
          (*a0).field_0x80 = v14;
          (*a0).field_0x88 = v11;
          (*a0).field_0x90 = v12;
          (*a0).field_0xc8 = v8;
          (*a0).field_0xd0 = a3;
          (*a0).field_0x0 = v4;
          (*a0).field_0x8 = v20;
          (*a0).field_0x10 = v21;
          (*a0).field_0x18 = v1;
          (*a0).field_0x20 = v5;
          (*a0).field_0x28 = v1;
          (*a0).field_0xd8 = a4;
          (*a0).field_0xe0 = v7;
          (*a0).field_0xe8 = 0;
          (*a0).field_0xf0 = 0xff;
          return;
        }
      }
      else {
        dat_109519ee0 = v15;
        dat_109519ef0 = v3;
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  v5 = 0x1 as *mut ();
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
  v15 = dat_109519ee0;
  v3 = dat_109519ef0;
  /* kuna: unstructured goto to label_1005ba834 */ panic!("kuna: unstructured goto to label_1005ba834");
}
