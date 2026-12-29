// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101133c14; symbol: __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app
// Demangled: worktree_mount::directory_name_for::<thread::ThreadId>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: u8; // w23
  let mut v2: u8; // w10 | w11 | w16
  let mut v3: u32; // stack - 0xf0 | w22
  let mut v4: u32; // stack - 0xec | w21
  let mut v5: u32; // w11
  let mut v6: u32; // tmp
  let mut v7: [u8; 16]; // d0 | q0 | ram 0x107bc2470 | stack - 0x160
  let mut v8: u64; // d0 | stack - 0x160 | stack - 0xf0 | w21 | w22 | x23 | x8
  let mut v9: u64; // q0 | stack - 0x138 | stack - 0xc8
  let mut v10: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v11: *mut u8; // x0 | x1 | x20
  let mut v12: u64; // stack - 0x48 | stack - 0x90 | x2 | x21 | x8
  let mut v13: u64; // x22 | x8
  let mut v14: u64; // x14
  let mut v15: u64; // x16
  let mut v16: *mut u8; // stack - 0xe8 | x0 | x1 | x20
  let mut v17: u64; // x21
  let mut v18: [u8; 16]; // d1 | q1 | ram 0x107bc2480 | stack - 0x150
  let mut v19: i64; // d0 | stack - 0x140 | stack - 0xd0 | x8
  let mut v20: u64; // q0 | stack - 0x138
  let mut v21: u64; // d1 | stack - 0x130
  let mut v22: u64; // q1 | stack - 0x128
  let mut v23: u64; // d0 | stack - 0x120
  let mut v24: u64; // q0 | stack - 0x118
  let mut v25: u64; // d1 | stack - 0x110
  let mut v26: u64; // q1 | stack - 0x108
  let mut v27: u64; // d2 | stack - 0x100
  let mut v28: u8; // stack - 0x88 | stack - 0xf8 | w22
  let mut v29: [u8; 7]; // stack - 0xf7
  let mut v30: *mut u8; // stack - 0xe8 | x0 | x1 | x20 | x8
  let mut v31: u64; // d1 | stack - 0x150 | stack - 0xe0 | x9
  let mut v32: u64; // q1 | stack - 0x148 | stack - 0xd8
  let mut v33: i64; // d0 | stack - 0x140 | stack - 0xd0 | stack - 0xe0 | x8 | x9
  let mut v34: u64; // d1 | stack - 0x130 | stack - 0xc0
  let mut v35: u64; // q1 | stack - 0x128 | stack - 0xb8
  let mut v36: u64; // d0 | stack - 0x120 | stack - 0xb0
  let mut v37: u64; // q0 | stack - 0x118 | stack - 0xa8
  let mut v38: u64; // d1 | stack - 0x110 | stack - 0xa0
  let mut v39: u64; // q1 | stack - 0x108 | stack - 0x98
  let mut v40: u64; // d2 | stack - 0x100 | stack - 0x48 | stack - 0x90 | x21
  let mut v41: u64; // q2 | stack - 0x88
  let mut v42: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v43: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v44: u64; // stack - 0x50
  let mut v45: u64; // stack - 0x48 | stack - 0x90 | x21
  
  v28 = 0;
  v26 = 0;
  v27 = 0;
  v24 = 0;
  v25 = 0;
  v22 = 0;
  v23 = 0;
  v20 = 0;
  v21 = 0;
  v7._0_16_ = dat_107bc2470;
  v18._0_16_ = dat_107bc2480;
  v19 = 0;
  v17 = 0x10;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut a1[4],0x10);
  v8 = *a1;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  v1 = *(&mut a1[1] as *mut u8);
  v8 = v1 as u64;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  if v1 & 1 == 0 {
    v17 = 0x14;
    v8 = 0x14;
    __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  }
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,a1 as i64 + 9,v17);
  v33 = v19;
  v9 = v20;
  v34 = v21;
  v35 = v22;
  v36 = v23;
  v37 = v24;
  v38 = v25;
  v39 = v26;
  v40 = v27;
  v8 = v7._0_8_;
  v30 = v7._8_8_ as *mut u8;
  v31 = v18._0_8_;
  v32 = v18._8_8_;
  v16 = &mut v9 as *mut u8;
  v13 = v28 as u64;
  v12 = v19 << 9 | v13 << 3;
  v12 = (v12 & 0xff00ff00ff00ff00) >> 8 | (v12 & 0xff00ff00ff00ff) << 8;
  v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
  v12 = v12 >> 0x20 | v12 << 0x20;
  v16[v13] = 0x80;
  v41 = CONCAT71(v29,v28);
  if v28 != 0x3f {
    bzero((&mut v9 as i64 + v13 + 1) as *mut (),v13 ^ 0x3f);
    if 7 < v13 ^ 0x38 {
      v11 = v16;
      v40 = v12;
      /* kuna: unstructured goto to label_101133d70 */ panic!("kuna: unstructured goto to label_101133d70");
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v16,1);
  v10._0_16_ = ZEXT816(0);
  v44 = 0;
  v11 = v10;
  v42._0_16_ = v10._0_16_;
  v43._0_16_ = v10._0_16_;
  v45 = v12;
// label_101133d70:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v11,1);
  v3 = v8 as u32;
  v4 = v8._4_4_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(0xc,1) as *mut u8;
  if v11 != core::ptr::null_mut__ { // branch-flip
    v6 = v3 & 0xff00ff;
    v3 = (v3 & 0xff00ff00) >> 8 | v6 << 8;
    v4 = (v4 & 0xff00ff00) >> 8 | (v4 & 0xff00ff) << 8;
    v5 = v4 >> 0x10 | v4 << 0x10;
    v13 = (v3 & 0xff0000) as u64 | ((v6 >> 0x10) as u64) << 8;
    v14 = (((v3 & 0xffff) >> 8) as u64) << 8 | (v5 & 0xff) as u64;
    v15 = (v5 & 0xff00) as u64 | v14 << 0x10;
    v12 = v15 | v4 & 0xff;
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v12 << 0x20 | v5 as u64) >> 0x18 & 0xffffffff) >> 5 & 0x1f];
    v11[0xb] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xffff) >> 8) as u64 & 0x1f];
    v11[10] = v2;
    v11[9] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xff) >> 2) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v15 >> 0xc & 0x1f];
    v11[8] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v12 >> 7 & 0x1f];
    v11[7] = v2;
    v11[6] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v5 & 0xff) >> 1) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v3 & 0xffff) >> 0xb];
    v11[5] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v14 >> 6 & 0x1f];
    v11[4] = v2;
    v11[3] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v3 & 0xff) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v6 >> 0x12) as u64 & 0x1f];
    v11[2] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v13 | v3 & 0xff) >> 5 & 0x1f];
    v11[1] = v2;
    *v11 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v13 >> 0xf & 0x1f];
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v8,v11,0xc);
    v16 = v11;
    if v8 != 1 {
      *a0 = 0xc;
      a0[1] = v11 as u64;
      a0[2] = 0xc;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  }
  v33 = v31;
  v8 = 0xc;
  v31 = 0xc;
  v32 = v30 as u64;
  v30 = v16;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_alphabet_is_ASCII_,0x11,&mut v8,0x109584ec8,0x10957fd10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101133ef4; symbol: __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forNtCsghpBqRFaYSg_4uuid4UuidECs8hsSsqM5tuH_9delta_app
// Demangled: worktree_mount::directory_name_for::<uuid::Uuid>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forNtCsghpBqRFaYSg_4uuid4UuidECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: u64)
{
  let mut v1: u8; // w10 | w11 | w16
  let mut v2: u32; // stack - 0xf0 | w22
  let mut v3: u32; // stack - 0xec | w21
  let mut v4: u32; // w11
  let mut v5: u32; // tmp
  let mut v6: [u8; 16]; // d0 | q0 | ram 0x107bc2470 | stack - 0x160
  let mut v7: u64; // q0 | stack - 0x138 | stack - 0xc8
  let mut v8: i64; // d0 | stack - 0x160 | stack - 0xf0 | w21 | w22 | x8
  let mut v9: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v10: *mut u8; // x0 | x1 | x20
  let mut v11: u64; // stack - 0x48 | stack - 0x90 | x2 | x21 | x8
  let mut v12: u64; // x22 | x8
  let mut v13: u64; // x14
  let mut v14: u64; // x16
  let mut v15: *mut u8; // stack - 0xe8 | x0 | x1 | x20
  let mut v16: [u8; 16]; // d1 | q1 | ram 0x107bc2480 | stack - 0x150
  let mut v17: i64; // d0 | stack - 0x140 | stack - 0xd0 | x8
  let mut v18: u64; // q0 | stack - 0x138
  let mut v19: u64; // d1 | stack - 0x130
  let mut v20: u64; // q1 | stack - 0x128
  let mut v21: u64; // d0 | stack - 0x120
  let mut v22: u64; // q0 | stack - 0x118
  let mut v23: u64; // d1 | stack - 0x110
  let mut v24: u64; // q1 | stack - 0x108
  let mut v25: u64; // d2 | stack - 0x100
  let mut v26: u8; // stack - 0x88 | stack - 0xf8 | w22
  let mut v27: [u8; 7]; // stack - 0xf7
  let mut v28: *mut u8; // stack - 0xe8 | x0 | x1 | x20 | x8
  let mut v29: u64; // d1 | stack - 0x150 | stack - 0xe0 | x9
  let mut v30: u64; // q1 | stack - 0x148 | stack - 0xd8
  let mut v31: i64; // d0 | stack - 0x140 | stack - 0xd0 | stack - 0xe0 | x8 | x9
  let mut v32: u64; // d1 | stack - 0x130 | stack - 0xc0
  let mut v33: u64; // q1 | stack - 0x128 | stack - 0xb8
  let mut v34: u64; // d0 | stack - 0x120 | stack - 0xb0
  let mut v35: u64; // q0 | stack - 0x118 | stack - 0xa8
  let mut v36: u64; // d1 | stack - 0x110 | stack - 0xa0
  let mut v37: u64; // q1 | stack - 0x108 | stack - 0x98
  let mut v38: u64; // d2 | stack - 0x100 | stack - 0x48 | stack - 0x90 | x21
  let mut v39: u64; // q2 | stack - 0x88
  let mut v40: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v41: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v42: u64; // stack - 0x50
  let mut v43: u64; // stack - 0x48 | stack - 0x90 | x21
  
  v26 = 0;
  v24 = 0;
  v25 = 0;
  v22 = 0;
  v23 = 0;
  v20 = 0;
  v21 = 0;
  v18 = 0;
  v19 = 0;
  v6._0_16_ = dat_107bc2470;
  v16._0_16_ = dat_107bc2480;
  v17 = 0;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v6,a1,0x10);
  v31 = v17;
  v7 = v18;
  v32 = v19;
  v33 = v20;
  v34 = v21;
  v35 = v22;
  v36 = v23;
  v37 = v24;
  v38 = v25;
  v8 = v6._0_8_;
  v28 = v6._8_8_ as *mut u8;
  v29 = v16._0_8_;
  v30 = v16._8_8_;
  v15 = &mut v7 as *mut u8;
  v12 = v26 as u64;
  v11 = v17 << 9 | v12 << 3;
  v11 = (v11 & 0xff00ff00ff00ff00) >> 8 | (v11 & 0xff00ff00ff00ff) << 8;
  v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
  v11 = v11 >> 0x20 | v11 << 0x20;
  v15[v12] = 0x80;
  v39 = CONCAT71(v27,v26);
  if v26 != 0x3f {
    bzero((&mut v7 as i64 + v12 + 1) as *mut (),v12 ^ 0x3f);
    if 7 < v12 ^ 0x38 {
      v10 = v15;
      v38 = v11;
      /* kuna: unstructured goto to label_101133fec */ panic!("kuna: unstructured goto to label_101133fec");
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v15,1);
  v9._0_16_ = ZEXT816(0);
  v42 = 0;
  v10 = v9;
  v40._0_16_ = v9._0_16_;
  v41._0_16_ = v9._0_16_;
  v43 = v11;
// label_101133fec:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v10,1);
  v2 = v8 as u32;
  v3 = v8._4_4_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v10 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(0xc,1) as *mut u8;
  if v10 != core::ptr::null_mut__ { // branch-flip
    v5 = v2 & 0xff00ff;
    v2 = (v2 & 0xff00ff00) >> 8 | v5 << 8;
    v3 = (v3 & 0xff00ff00) >> 8 | (v3 & 0xff00ff) << 8;
    v4 = v3 >> 0x10 | v3 << 0x10;
    v12 = (v2 & 0xff0000) as u64 | ((v5 >> 0x10) as u64) << 8;
    v13 = (((v2 & 0xffff) >> 8) as u64) << 8 | (v4 & 0xff) as u64;
    v14 = (v4 & 0xff00) as u64 | v13 << 0x10;
    v11 = v14 | v3 & 0xff;
    v1 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v11 << 0x20 | v4 as u64) >> 0x18 & 0xffffffff) >> 5 & 0x1f];
    v10[0xb] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v3 & 0xffff) >> 8) as u64 & 0x1f];
    v10[10] = v1;
    v10[9] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v3 & 0xff) >> 2) as u64 & 0x1f];
    v1 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v14 >> 0xc & 0x1f];
    v10[8] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v11 >> 7 & 0x1f];
    v10[7] = v1;
    v10[6] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xff) >> 1) as u64 & 0x1f];
    v1 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v2 & 0xffff) >> 0xb];
    v10[5] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v13 >> 6 & 0x1f];
    v10[4] = v1;
    v10[3] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v2 & 0xff) as u64 & 0x1f];
    v1 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v5 >> 0x12) as u64 & 0x1f];
    v10[2] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v12 | v2 & 0xff) >> 5 & 0x1f];
    v10[1] = v1;
    *v10 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v12 >> 0xf & 0x1f];
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v8,v10,0xc);
    v15 = v10;
    if v8 != 1 {
      *a0 = 0xc;
      a0[1] = v10 as u64;
      a0[2] = 0xc;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  }
  v31 = v29;
  v8 = 0xc;
  v29 = 0xc;
  v30 = v28 as u64;
  v28 = v15;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_alphabet_is_ASCII_,0x11,&mut v8,0x109584ec8,0x10957fd10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101134170; symbol: __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forNtNtCsd3o7nXBhynO_6thread9subagents19AttachedSubagentRefECs8hsSsqM5tuH_9delta_app
// Demangled: worktree_mount::directory_name_for::<thread::subagents::AttachedSubagentRef>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forNtNtCsd3o7nXBhynO_6thread9subagents19AttachedSubagentRefECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: u8; // w22
  let mut v2: u8; // w10 | w11 | w16
  let mut v3: u32; // stack - 0xf0 | w22
  let mut v4: u32; // stack - 0xec | w21
  let mut v5: u32; // w11
  let mut v6: u32; // tmp
  let mut v7: [u8; 16]; // d0 | q0 | ram 0x107bc2470 | stack - 0x160
  let mut v8: u64; // d0 | stack - 0x160 | stack - 0xf0 | w21 | w22 | x22 | x8
  let mut v9: u64; // q0 | stack - 0x138 | stack - 0xc8
  let mut v10: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v11: *mut u8; // x0 | x1 | x20
  let mut v12: u64; // stack - 0x48 | stack - 0x90 | x2 | x21 | x8
  let mut v13: u64; // x22 | x8
  let mut v14: u64; // x14
  let mut v15: u64; // x16
  let mut v16: *mut u8; // stack - 0xe8 | x0 | x1 | x20
  let mut v17: u64; // x21
  let mut v18: [u8; 16]; // d1 | q1 | ram 0x107bc2480 | stack - 0x150
  let mut v19: i64; // d0 | stack - 0x140 | stack - 0xd0 | x8
  let mut v20: u64; // q0 | stack - 0x138
  let mut v21: u64; // d1 | stack - 0x130
  let mut v22: u64; // q1 | stack - 0x128
  let mut v23: u64; // d0 | stack - 0x120
  let mut v24: u64; // q0 | stack - 0x118
  let mut v25: u64; // d1 | stack - 0x110
  let mut v26: u64; // q1 | stack - 0x108
  let mut v27: u64; // d2 | stack - 0x100
  let mut v28: u8; // stack - 0x88 | stack - 0xf8 | w22
  let mut v29: [u8; 7]; // stack - 0xf7
  let mut v30: *mut u8; // stack - 0xe8 | x0 | x1 | x20 | x8
  let mut v31: u64; // d1 | stack - 0x150 | stack - 0xe0 | x9
  let mut v32: u64; // q1 | stack - 0x148 | stack - 0xd8
  let mut v33: i64; // d0 | stack - 0x140 | stack - 0xd0 | stack - 0xe0 | x8 | x9
  let mut v34: u64; // d1 | stack - 0x130 | stack - 0xc0
  let mut v35: u64; // q1 | stack - 0x128 | stack - 0xb8
  let mut v36: u64; // d0 | stack - 0x120 | stack - 0xb0
  let mut v37: u64; // q0 | stack - 0x118 | stack - 0xa8
  let mut v38: u64; // d1 | stack - 0x110 | stack - 0xa0
  let mut v39: u64; // q1 | stack - 0x108 | stack - 0x98
  let mut v40: u64; // d2 | stack - 0x100 | stack - 0x48 | stack - 0x90 | x21
  let mut v41: u64; // q2 | stack - 0x88
  let mut v42: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v43: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v44: u64; // stack - 0x50
  let mut v45: u64; // stack - 0x48 | stack - 0x90 | x21
  
  v28 = 0;
  v26 = 0;
  v27 = 0;
  v24 = 0;
  v25 = 0;
  v22 = 0;
  v23 = 0;
  v20 = 0;
  v21 = 0;
  v7._0_16_ = dat_107bc2470;
  v18._0_16_ = dat_107bc2480;
  v19 = 0;
  v17 = 0x10;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut a1[4],0x10);
  v8 = *a1;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  v1 = *(&mut a1[1] as *mut u8);
  v8 = v1 as u64;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  if v1 & 1 == 0 {
    v17 = 0x14;
    v8 = 0x14;
    __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  }
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,a1 as i64 + 9,v17);
  v8 = a1[6];
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  v33 = v19;
  v9 = v20;
  v34 = v21;
  v35 = v22;
  v36 = v23;
  v37 = v24;
  v38 = v25;
  v39 = v26;
  v40 = v27;
  v8 = v7._0_8_;
  v30 = v7._8_8_ as *mut u8;
  v31 = v18._0_8_;
  v32 = v18._8_8_;
  v16 = &mut v9 as *mut u8;
  v13 = v28 as u64;
  v12 = v19 << 9 | v13 << 3;
  v12 = (v12 & 0xff00ff00ff00ff00) >> 8 | (v12 & 0xff00ff00ff00ff) << 8;
  v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
  v12 = v12 >> 0x20 | v12 << 0x20;
  v16[v13] = 0x80;
  v41 = CONCAT71(v29,v28);
  if v28 != 0x3f {
    bzero((&mut v9 as i64 + v13 + 1) as *mut (),v13 ^ 0x3f);
    if 7 < v13 ^ 0x38 {
      v11 = v16;
      v40 = v12;
      /* kuna: unstructured goto to label_1011342e4 */ panic!("kuna: unstructured goto to label_1011342e4");
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v16,1);
  v10._0_16_ = ZEXT816(0);
  v44 = 0;
  v11 = v10;
  v42._0_16_ = v10._0_16_;
  v43._0_16_ = v10._0_16_;
  v45 = v12;
// label_1011342e4:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v11,1);
  v3 = v8 as u32;
  v4 = v8._4_4_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(0xc,1) as *mut u8;
  if v11 != core::ptr::null_mut__ { // branch-flip
    v6 = v3 & 0xff00ff;
    v3 = (v3 & 0xff00ff00) >> 8 | v6 << 8;
    v4 = (v4 & 0xff00ff00) >> 8 | (v4 & 0xff00ff) << 8;
    v5 = v4 >> 0x10 | v4 << 0x10;
    v13 = (v3 & 0xff0000) as u64 | ((v6 >> 0x10) as u64) << 8;
    v14 = (((v3 & 0xffff) >> 8) as u64) << 8 | (v5 & 0xff) as u64;
    v15 = (v5 & 0xff00) as u64 | v14 << 0x10;
    v12 = v15 | v4 & 0xff;
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v12 << 0x20 | v5 as u64) >> 0x18 & 0xffffffff) >> 5 & 0x1f];
    v11[0xb] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xffff) >> 8) as u64 & 0x1f];
    v11[10] = v2;
    v11[9] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xff) >> 2) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v15 >> 0xc & 0x1f];
    v11[8] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v12 >> 7 & 0x1f];
    v11[7] = v2;
    v11[6] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v5 & 0xff) >> 1) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v3 & 0xffff) >> 0xb];
    v11[5] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v14 >> 6 & 0x1f];
    v11[4] = v2;
    v11[3] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v3 & 0xff) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v6 >> 0x12) as u64 & 0x1f];
    v11[2] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v13 | v3 & 0xff) >> 5 & 0x1f];
    v11[1] = v2;
    *v11 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v13 >> 0xf & 0x1f];
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v8,v11,0xc);
    v16 = v11;
    if v8 != 1 {
      *a0 = 0xc;
      a0[1] = v11 as u64;
      a0[2] = 0xc;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  }
  v33 = v31;
  v8 = 0xc;
  v31 = 0xc;
  v32 = v30 as u64;
  v30 = v16;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_alphabet_is_ASCII_,0x11,&mut v8,0x109584ec8,0x10957fd10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101134468; symbol: __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forRNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app
// Demangled: worktree_mount::directory_name_for::<&thread::ThreadId>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forRNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: u8; // w23
  let mut v2: u8; // w10 | w11 | w16
  let mut v3: u32; // stack - 0xf0 | w22
  let mut v4: u32; // stack - 0xec | w21
  let mut v5: u32; // w11
  let mut v6: u32; // tmp
  let mut v7: [u8; 16]; // d0 | q0 | ram 0x107bc2470 | stack - 0x160
  let mut v8: u64; // d0 | stack - 0x160 | stack - 0xf0 | w21 | w22 | x23 | x8
  let mut v9: u64; // q0 | stack - 0x138 | stack - 0xc8
  let mut v10: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v11: *mut u8; // x0 | x1 | x20
  let mut v12: u64; // stack - 0x48 | stack - 0x90 | x2 | x21 | x8
  let mut v13: u64; // x22 | x8
  let mut v14: u64; // x14
  let mut v15: u64; // x16
  let mut v16: *mut u8; // stack - 0xe8 | x0 | x1 | x20
  let mut v17: u64; // x21
  let mut v18: [u8; 16]; // d1 | q1 | ram 0x107bc2480 | stack - 0x150
  let mut v19: i64; // d0 | stack - 0x140 | stack - 0xd0 | x8
  let mut v20: u64; // q0 | stack - 0x138
  let mut v21: u64; // d1 | stack - 0x130
  let mut v22: u64; // q1 | stack - 0x128
  let mut v23: u64; // d0 | stack - 0x120
  let mut v24: u64; // q0 | stack - 0x118
  let mut v25: u64; // d1 | stack - 0x110
  let mut v26: u64; // q1 | stack - 0x108
  let mut v27: u64; // d2 | stack - 0x100
  let mut v28: u8; // stack - 0x88 | stack - 0xf8 | w22
  let mut v29: [u8; 7]; // stack - 0xf7
  let mut v30: *mut u8; // stack - 0xe8 | x0 | x1 | x20 | x8
  let mut v31: u64; // d1 | stack - 0x150 | stack - 0xe0 | x9
  let mut v32: u64; // q1 | stack - 0x148 | stack - 0xd8
  let mut v33: i64; // d0 | stack - 0x140 | stack - 0xd0 | stack - 0xe0 | x8 | x9
  let mut v34: u64; // d1 | stack - 0x130 | stack - 0xc0
  let mut v35: u64; // q1 | stack - 0x128 | stack - 0xb8
  let mut v36: u64; // d0 | stack - 0x120 | stack - 0xb0
  let mut v37: u64; // q0 | stack - 0x118 | stack - 0xa8
  let mut v38: u64; // d1 | stack - 0x110 | stack - 0xa0
  let mut v39: u64; // q1 | stack - 0x108 | stack - 0x98
  let mut v40: u64; // d2 | stack - 0x100 | stack - 0x48 | stack - 0x90 | x21
  let mut v41: u64; // q2 | stack - 0x88
  let mut v42: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v43: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v44: u64; // stack - 0x50
  let mut v45: u64; // stack - 0x48 | stack - 0x90 | x21
  
  v28 = 0;
  v26 = 0;
  v27 = 0;
  v24 = 0;
  v25 = 0;
  v22 = 0;
  v23 = 0;
  v20 = 0;
  v21 = 0;
  v7._0_16_ = dat_107bc2470;
  v18._0_16_ = dat_107bc2480;
  v19 = 0;
  v17 = 0x10;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut a1[4],0x10);
  v8 = *a1;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  v1 = *(&mut a1[1] as *mut u8);
  v8 = v1 as u64;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  if v1 & 1 == 0 {
    v17 = 0x14;
    v8 = 0x14;
    __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  }
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,a1 as i64 + 9,v17);
  v33 = v19;
  v9 = v20;
  v34 = v21;
  v35 = v22;
  v36 = v23;
  v37 = v24;
  v38 = v25;
  v39 = v26;
  v40 = v27;
  v8 = v7._0_8_;
  v30 = v7._8_8_ as *mut u8;
  v31 = v18._0_8_;
  v32 = v18._8_8_;
  v16 = &mut v9 as *mut u8;
  v13 = v28 as u64;
  v12 = v19 << 9 | v13 << 3;
  v12 = (v12 & 0xff00ff00ff00ff00) >> 8 | (v12 & 0xff00ff00ff00ff) << 8;
  v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
  v12 = v12 >> 0x20 | v12 << 0x20;
  v16[v13] = 0x80;
  v41 = CONCAT71(v29,v28);
  if v28 != 0x3f {
    bzero((&mut v9 as i64 + v13 + 1) as *mut (),v13 ^ 0x3f);
    if 7 < v13 ^ 0x38 {
      v11 = v16;
      v40 = v12;
      /* kuna: unstructured goto to label_1011345c4 */ panic!("kuna: unstructured goto to label_1011345c4");
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v16,1);
  v10._0_16_ = ZEXT816(0);
  v44 = 0;
  v11 = v10;
  v42._0_16_ = v10._0_16_;
  v43._0_16_ = v10._0_16_;
  v45 = v12;
// label_1011345c4:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v11,1);
  v3 = v8 as u32;
  v4 = v8._4_4_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(0xc,1) as *mut u8;
  if v11 != core::ptr::null_mut__ { // branch-flip
    v6 = v3 & 0xff00ff;
    v3 = (v3 & 0xff00ff00) >> 8 | v6 << 8;
    v4 = (v4 & 0xff00ff00) >> 8 | (v4 & 0xff00ff) << 8;
    v5 = v4 >> 0x10 | v4 << 0x10;
    v13 = (v3 & 0xff0000) as u64 | ((v6 >> 0x10) as u64) << 8;
    v14 = (((v3 & 0xffff) >> 8) as u64) << 8 | (v5 & 0xff) as u64;
    v15 = (v5 & 0xff00) as u64 | v14 << 0x10;
    v12 = v15 | v4 & 0xff;
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v12 << 0x20 | v5 as u64) >> 0x18 & 0xffffffff) >> 5 & 0x1f];
    v11[0xb] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xffff) >> 8) as u64 & 0x1f];
    v11[10] = v2;
    v11[9] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xff) >> 2) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v15 >> 0xc & 0x1f];
    v11[8] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v12 >> 7 & 0x1f];
    v11[7] = v2;
    v11[6] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v5 & 0xff) >> 1) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v3 & 0xffff) >> 0xb];
    v11[5] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v14 >> 6 & 0x1f];
    v11[4] = v2;
    v11[3] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v3 & 0xff) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v6 >> 0x12) as u64 & 0x1f];
    v11[2] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v13 | v3 & 0xff) >> 5 & 0x1f];
    v11[1] = v2;
    *v11 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v13 >> 0xf & 0x1f];
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v8,v11,0xc);
    v16 = v11;
    if v8 != 1 {
      *a0 = 0xc;
      a0[1] = v11 as u64;
      a0[2] = 0xc;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  }
  v33 = v31;
  v8 = 0xc;
  v31 = 0xc;
  v32 = v30 as u64;
  v30 = v16;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_alphabet_is_ASCII_,0x11,&mut v8,0x109584ec8,0x10957fd10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101134748; symbol: __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forTReNtCsd3o7nXBhynO_6thread8ThreadIdBR_EECs8hsSsqM5tuH_9delta_app
// Demangled: worktree_mount::directory_name_for::<(&str, thread::ThreadId, &str)>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forTReNtCsd3o7nXBhynO_6thread8ThreadIdBR_EECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: u8; // w23
  let mut v2: u8; // w10 | w11 | w16
  let mut v3: u32; // stack - 0xf0 | w22
  let mut v4: u32; // stack - 0xec | w21
  let mut v5: u32; // w11
  let mut v6: u32; // tmp
  let mut v7: [u8; 16]; // d0 | q0 | ram 0x107bc2470 | stack - 0x160
  let mut v8: u64; // d0 | stack - 0x160 | stack - 0xf0 | w21 | w22 | x23 | x8
  let mut v9: u64; // q0 | stack - 0x138 | stack - 0xc8
  let mut v10: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v11: *mut u8; // x0 | x1 | x20
  let mut v12: u64; // stack - 0x48 | stack - 0x90 | x2 | x21 | x8
  let mut v13: u64; // x22 | x8
  let mut v14: u64; // x14
  let mut v15: u64; // x16
  let mut v16: *mut u8; // stack - 0xe8 | x0 | x1 | x20
  let mut v17: u64; // x21
  let mut v18: [u8; 16]; // d1 | q1 | ram 0x107bc2480 | stack - 0x150
  let mut v19: i64; // d0 | stack - 0x140 | stack - 0xd0 | x8
  let mut v20: u64; // q0 | stack - 0x138
  let mut v21: u64; // d1 | stack - 0x130
  let mut v22: u64; // q1 | stack - 0x128
  let mut v23: u64; // d0 | stack - 0x120
  let mut v24: u64; // q0 | stack - 0x118
  let mut v25: u64; // d1 | stack - 0x110
  let mut v26: u64; // q1 | stack - 0x108
  let mut v27: u64; // d2 | stack - 0x100
  let mut v28: u8; // stack - 0x88 | stack - 0xf8 | w22
  let mut v29: [u8; 7]; // stack - 0xf7
  let mut v30: *mut u8; // stack - 0xe8 | x0 | x1 | x20 | x8
  let mut v31: u64; // d1 | stack - 0x150 | stack - 0xe0 | x9
  let mut v32: u64; // q1 | stack - 0x148 | stack - 0xd8
  let mut v33: i64; // d0 | stack - 0x140 | stack - 0xd0 | stack - 0xe0 | x8 | x9
  let mut v34: u64; // d1 | stack - 0x130 | stack - 0xc0
  let mut v35: u64; // q1 | stack - 0x128 | stack - 0xb8
  let mut v36: u64; // d0 | stack - 0x120 | stack - 0xb0
  let mut v37: u64; // q0 | stack - 0x118 | stack - 0xa8
  let mut v38: u64; // d1 | stack - 0x110 | stack - 0xa0
  let mut v39: u64; // q1 | stack - 0x108 | stack - 0x98
  let mut v40: u64; // d2 | stack - 0x100 | stack - 0x48 | stack - 0x90 | x21
  let mut v41: u64; // q2 | stack - 0x88
  let mut v42: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v43: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v44: u64; // stack - 0x50
  let mut v45: u64; // stack - 0x48 | stack - 0x90 | x21
  
  v28 = 0;
  v26 = 0;
  v27 = 0;
  v24 = 0;
  v25 = 0;
  v22 = 0;
  v23 = 0;
  v20 = 0;
  v21 = 0;
  v7._0_16_ = dat_107bc2470;
  v18._0_16_ = dat_107bc2480;
  v19 = 0;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,a1[6],a1[7]);
  v8 = CONCAT71(v8._1_7_,0xff);
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,1);
  v17 = 0x10;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut a1[4],0x10);
  v8 = *a1;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  v1 = *(&mut a1[1] as *mut u8);
  v8 = v1 as u64;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  if v1 & 1 == 0 {
    v17 = 0x14;
    v8 = 0x14;
    __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  }
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,a1 as i64 + 9,v17);
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,a1[8],a1[9]);
  v8 = CONCAT71(v8._1_7_,0xff);
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,1);
  v33 = v19;
  v9 = v20;
  v34 = v21;
  v35 = v22;
  v36 = v23;
  v37 = v24;
  v38 = v25;
  v39 = v26;
  v40 = v27;
  v8 = v7._0_8_;
  v30 = v7._8_8_ as *mut u8;
  v31 = v18._0_8_;
  v32 = v18._8_8_;
  v16 = &mut v9 as *mut u8;
  v13 = v28 as u64;
  v12 = v19 << 9 | v13 << 3;
  v12 = (v12 & 0xff00ff00ff00ff00) >> 8 | (v12 & 0xff00ff00ff00ff) << 8;
  v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
  v12 = v12 >> 0x20 | v12 << 0x20;
  v16[v13] = 0x80;
  v41 = CONCAT71(v29,v28);
  if v28 != 0x3f {
    bzero((&mut v9 as i64 + v13 + 1) as *mut (),v13 ^ 0x3f);
    if 7 < v13 ^ 0x38 {
      v11 = v16;
      v40 = v12;
      /* kuna: unstructured goto to label_1011348e8 */ panic!("kuna: unstructured goto to label_1011348e8");
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v16,1);
  v10._0_16_ = ZEXT816(0);
  v44 = 0;
  v11 = v10;
  v42._0_16_ = v10._0_16_;
  v43._0_16_ = v10._0_16_;
  v45 = v12;
// label_1011348e8:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v11,1);
  v3 = v8 as u32;
  v4 = v8._4_4_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(0xc,1) as *mut u8;
  if v11 != core::ptr::null_mut__ { // branch-flip
    v6 = v3 & 0xff00ff;
    v3 = (v3 & 0xff00ff00) >> 8 | v6 << 8;
    v4 = (v4 & 0xff00ff00) >> 8 | (v4 & 0xff00ff) << 8;
    v5 = v4 >> 0x10 | v4 << 0x10;
    v13 = (v3 & 0xff0000) as u64 | ((v6 >> 0x10) as u64) << 8;
    v14 = (((v3 & 0xffff) >> 8) as u64) << 8 | (v5 & 0xff) as u64;
    v15 = (v5 & 0xff00) as u64 | v14 << 0x10;
    v12 = v15 | v4 & 0xff;
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v12 << 0x20 | v5 as u64) >> 0x18 & 0xffffffff) >> 5 & 0x1f];
    v11[0xb] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xffff) >> 8) as u64 & 0x1f];
    v11[10] = v2;
    v11[9] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xff) >> 2) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v15 >> 0xc & 0x1f];
    v11[8] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v12 >> 7 & 0x1f];
    v11[7] = v2;
    v11[6] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v5 & 0xff) >> 1) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v3 & 0xffff) >> 0xb];
    v11[5] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v14 >> 6 & 0x1f];
    v11[4] = v2;
    v11[3] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v3 & 0xff) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v6 >> 0x12) as u64 & 0x1f];
    v11[2] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v13 | v3 & 0xff) >> 5 & 0x1f];
    v11[1] = v2;
    *v11 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v13 >> 0xf & 0x1f];
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v8,v11,0xc);
    v16 = v11;
    if v8 != 1 {
      *a0 = 0xc;
      a0[1] = v11 as u64;
      a0[2] = 0xc;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  }
  v33 = v31;
  v8 = 0xc;
  v31 = 0xc;
  v32 = v30 as u64;
  v30 = v16;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_alphabet_is_ASCII_,0x11,&mut v8,0x109584ec8,0x10957fd10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101134a6c; symbol: __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forTReNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdNtNtBX_5delta10TimelineIdRNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufEECs8hsSsqM5tuH_9delta_app
// Demangled: worktree_mount::directory_name_for::<(&str, deltadb::history::HistoryId, deltadb::delta::TimelineId, &path::abs_path::AbsPathBuf)>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forTReNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdNtNtBX_5delta10TimelineIdRNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufEECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: u8; // w23
  let mut v2: u8; // w10 | w11 | w16
  let mut v3: u32; // stack - 0xf0 | w22
  let mut v4: u32; // stack - 0xec | w21
  let mut v5: u32; // w11
  let mut v6: u32; // tmp
  let mut v7: [u8; 16]; // d0 | q0 | ram 0x107bc2470 | stack - 0x160
  let mut v8: u64; // d0 | stack - 0x160 | stack - 0xf0 | w21 | w22 | x23 | x8
  let mut v9: u64; // q0 | stack - 0x138 | stack - 0xc8
  let mut v10: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v11: *mut u8; // x0 | x1 | x20
  let mut v12: u64; // stack - 0x48 | stack - 0x90 | x2 | x21 | x8
  let mut v13: u64; // x22 | x8
  let mut v14: u64; // x14
  let mut v15: u64; // x16
  let mut v16: *mut u8; // stack - 0xe8 | x0 | x1 | x20
  let mut v17: u64; // x21
  let mut v18: [u8; 16]; // d1 | q1 | ram 0x107bc2480 | stack - 0x150
  let mut v19: i64; // d0 | stack - 0x140 | stack - 0xd0 | x8
  let mut v20: u64; // q0 | stack - 0x138
  let mut v21: u64; // d1 | stack - 0x130
  let mut v22: u64; // q1 | stack - 0x128
  let mut v23: u64; // d0 | stack - 0x120
  let mut v24: u64; // q0 | stack - 0x118
  let mut v25: u64; // d1 | stack - 0x110
  let mut v26: u64; // q1 | stack - 0x108
  let mut v27: u64; // d2 | stack - 0x100
  let mut v28: u8; // stack - 0x88 | stack - 0xf8 | w22
  let mut v29: [u8; 7]; // stack - 0xf7
  let mut v30: *mut u8; // stack - 0xe8 | x0 | x1 | x20 | x8
  let mut v31: u64; // d1 | stack - 0x150 | stack - 0xe0 | x9
  let mut v32: u64; // q1 | stack - 0x148 | stack - 0xd8
  let mut v33: i64; // d0 | stack - 0x140 | stack - 0xd0 | stack - 0xe0 | x8 | x9
  let mut v34: u64; // d1 | stack - 0x130 | stack - 0xc0
  let mut v35: u64; // q1 | stack - 0x128 | stack - 0xb8
  let mut v36: u64; // d0 | stack - 0x120 | stack - 0xb0
  let mut v37: u64; // q0 | stack - 0x118 | stack - 0xa8
  let mut v38: u64; // d1 | stack - 0x110 | stack - 0xa0
  let mut v39: u64; // q1 | stack - 0x108 | stack - 0x98
  let mut v40: u64; // d2 | stack - 0x100 | stack - 0x48 | stack - 0x90 | x21
  let mut v41: u64; // q2 | stack - 0x88
  let mut v42: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v43: [u8; 16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  let mut v44: u64; // stack - 0x50
  let mut v45: u64; // stack - 0x48 | stack - 0x90 | x21
  
  v28 = 0;
  v26 = 0;
  v27 = 0;
  v24 = 0;
  v25 = 0;
  v22 = 0;
  v23 = 0;
  v20 = 0;
  v21 = 0;
  v7._0_16_ = dat_107bc2470;
  v18._0_16_ = dat_107bc2480;
  v19 = 0;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,a1[4],a1[5]);
  v8 = CONCAT71(v8._1_7_,0xff);
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,1);
  v17 = 0x10;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut a1[6],0x10);
  v8 = *a1;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  v1 = *(&mut a1[1] as *mut u8);
  v8 = v1 as u64;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  if v1 & 1 == 0 {
    v17 = 0x14;
    v8 = 0x14;
    __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  }
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,a1 as i64 + 9,v17);
  __RINvXs11_NtCs82bWklYMk3w_3std4pathNtB7_7PathBufNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs22YO9kUvf1T_14worktree_mount12Sha256HasherECs8hsSsqM5tuH_9delta_app(a1[8],v7);
  v33 = v19;
  v9 = v20;
  v34 = v21;
  v35 = v22;
  v36 = v23;
  v37 = v24;
  v38 = v25;
  v39 = v26;
  v40 = v27;
  v8 = v7._0_8_;
  v30 = v7._8_8_ as *mut u8;
  v31 = v18._0_8_;
  v32 = v18._8_8_;
  v16 = &mut v9 as *mut u8;
  v13 = v28 as u64;
  v12 = v19 << 9 | v13 << 3;
  v12 = (v12 & 0xff00ff00ff00ff00) >> 8 | (v12 & 0xff00ff00ff00ff) << 8;
  v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
  v12 = v12 >> 0x20 | v12 << 0x20;
  v16[v13] = 0x80;
  v41 = CONCAT71(v29,v28);
  if v28 != 0x3f {
    bzero((&mut v9 as i64 + v13 + 1) as *mut (),v13 ^ 0x3f);
    if 7 < v13 ^ 0x38 {
      v11 = v16;
      v40 = v12;
      /* kuna: unstructured goto to label_101134bf8 */ panic!("kuna: unstructured goto to label_101134bf8");
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v16,1);
  v10._0_16_ = ZEXT816(0);
  v44 = 0;
  v11 = v10;
  v42._0_16_ = v10._0_16_;
  v43._0_16_ = v10._0_16_;
  v45 = v12;
// label_101134bf8:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v8,v11,1);
  v3 = v8 as u32;
  v4 = v8._4_4_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(0xc,1) as *mut u8;
  if v11 != core::ptr::null_mut__ { // branch-flip
    v6 = v3 & 0xff00ff;
    v3 = (v3 & 0xff00ff00) >> 8 | v6 << 8;
    v4 = (v4 & 0xff00ff00) >> 8 | (v4 & 0xff00ff) << 8;
    v5 = v4 >> 0x10 | v4 << 0x10;
    v13 = (v3 & 0xff0000) as u64 | ((v6 >> 0x10) as u64) << 8;
    v14 = (((v3 & 0xffff) >> 8) as u64) << 8 | (v5 & 0xff) as u64;
    v15 = (v5 & 0xff00) as u64 | v14 << 0x10;
    v12 = v15 | v4 & 0xff;
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v12 << 0x20 | v5 as u64) >> 0x18 & 0xffffffff) >> 5 & 0x1f];
    v11[0xb] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xffff) >> 8) as u64 & 0x1f];
    v11[10] = v2;
    v11[9] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v4 & 0xff) >> 2) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v15 >> 0xc & 0x1f];
    v11[8] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v12 >> 7 & 0x1f];
    v11[7] = v2;
    v11[6] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[((v5 & 0xff) >> 1) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v3 & 0xffff) >> 0xb];
    v11[5] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v14 >> 6 & 0x1f];
    v11[4] = v2;
    v11[3] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v3 & 0xff) as u64 & 0x1f];
    v2 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v6 >> 0x12) as u64 & 0x1f];
    v11[2] = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[(v13 | v3 & 0xff) >> 5 & 0x1f];
    v11[1] = v2;
    *v11 = _0123456789abcdefghjkmnpqrstvwxyzalphabet_is_ASCII_[v13 >> 0xf & 0x1f];
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v8,v11,0xc);
    v16 = v11;
    if v8 != 1 {
      *a0 = 0xc;
      a0[1] = v11 as u64;
      a0[2] = 0xc;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  }
  v33 = v31;
  v8 = 0xc;
  v31 = 0xc;
  v32 = v30 as u64;
  v30 = v16;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_alphabet_is_ASCII_,0x11,&mut v8,0x109584ec8,0x10957fd10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101134dd8; symbol: __RINvMCs22YO9kUvf1T_14worktree_mountNtB3_14MountNamespace3newNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app
// Demangled: <worktree_mount::MountNamespace>::new::<thread::ThreadId>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMCs22YO9kUvf1T_14worktree_mountNtB3_14MountNamespace3newNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app() -> u64
{
  let mut v1: *mut u64; // x0 | x21 | x23
  let mut v2: i64; // stack - 0x58 | x1
  let mut v3: *mut u64; // x0 | x21 | x23
  let mut v4: u64; // x0
  let mut v5: i64; // x1 | x22
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: *mut (); // stack - 0x50 | x20
  let mut v8: u64; // stack - 0x48 | x1 | x19
  
  __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app(&mut v2);
  v6 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v8);
  v5 = SUB168(v6,8);
  v3 = SUB168(v6,0);
  v1 = v3;
  if v5 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,v3) as *mut u64;
  }
  if v1 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v3,v5); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v1 = 1;
  v1[1] = 1;
  memcpy(&mut v1[2],v7,v8);
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v2,1);
  }
  v4 = v1 as u64;
  return v4;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101134e90; symbol: __RINvMCs22YO9kUvf1T_14worktree_mountNtB3_14MountNamespace3newNtNtCsd3o7nXBhynO_6thread9subagents19AttachedSubagentRefECs8hsSsqM5tuH_9delta_app
// Demangled: <worktree_mount::MountNamespace>::new::<thread::subagents::AttachedSubagentRef>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMCs22YO9kUvf1T_14worktree_mountNtB3_14MountNamespace3newNtNtCsd3o7nXBhynO_6thread9subagents19AttachedSubagentRefECs8hsSsqM5tuH_9delta_app() -> u64
{
  let mut v1: *mut u64; // x0 | x21 | x23
  let mut v2: i64; // stack - 0x58 | x1
  let mut v3: *mut u64; // x0 | x21 | x23
  let mut v4: u64; // x0
  let mut v5: i64; // x1 | x22
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: *mut (); // stack - 0x50 | x20
  let mut v8: u64; // stack - 0x48 | x1 | x19
  
  __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forNtNtCsd3o7nXBhynO_6thread9subagents19AttachedSubagentRefECs8hsSsqM5tuH_9delta_app(&mut v2);
  v6 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v8);
  v5 = SUB168(v6,8);
  v3 = SUB168(v6,0);
  v1 = v3;
  if v5 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,v3) as *mut u64;
  }
  if v1 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v3,v5); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v1 = 1;
  v1[1] = 1;
  memcpy(&mut v1[2],v7,v8);
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v2,1);
  }
  v4 = v1 as u64;
  return v4;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101139fe4; symbol: __RINvMse_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStore24wait_for_external_claimsINtNtNtCsbUEgOCc5a7I_12futures_util6future5ready5ReadyINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEECs8hsSsqM5tuH_9delta_app
// Demangled: <worktree_mount::WorktreeMountStore>::wait_for_external_claims::<futures_util::future::ready::Ready<core::result::Result<(), alloc::sync::Arc<anyhow::Error>>>>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMse_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStore24wait_for_external_claimsINtNtNtCsbUEgOCc5a7I_12futures_util6future5ready5ReadyINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEECs8hsSsqM5tuH_9delta_app(mut a0: *mut (), mut a1: u64, mut a2: u64)
{
  let mut v1: *mut u64; // x0 | x8
  let mut v2: i64; // x21
  let mut v3: i64; // x22
  let mut v4: [u8; 16]; // x1:x0
  
  v2 = *((a0 as i64 + 0x108) as *mut i64);
  if *((v2 + 0x10) as *mut i64) == 0 {
    *((v2 + 0x10) as *mut u64) = 0xffffffffffffffff;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v1 != core::ptr::null_mut__ {
      *v1 = a1;
      v1[1] = a2;
      v4 = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputINtNtB1g_6result6ResultuINtNtB1M_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEL_EEE3newCs8hsSsqM5tuH_9delta_app(v1,0x10957f558);
      v3 = *((v2 + 0x28) as *mut i64);
      if v3 == *((v2 + 0x18) as *mut i64) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEE8grow_oneCs8hsSsqM5tuH_9delta_app(v2 + 0x18);
      }
      v1 = (*((v2 + 0x20) as *mut i64) + v3 * 0x10) as *mut u64;
      *v1 = SUB168(v4,0);
      v1[1] = SUB168(v4,8);
      *((v2 + 0x28) as *mut i64) = v3 + 1;
      *((v2 + 0x10) as *mut i64) = *((v2 + 0x10) as *mut i64) + 1;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109580010); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10113a09c; symbol: __RINvMse_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStore24wait_for_external_claimsINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEECs8hsSsqM5tuH_9delta_app
// Demangled: <worktree_mount::WorktreeMountStore>::wait_for_external_claims::<futures_util::future::future::shared::Shared<scheduler::executor::Task<core::result::Result<(), alloc::sync::Arc<anyhow::Error>>>>>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMse_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStore24wait_for_external_claimsINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEECs8hsSsqM5tuH_9delta_app(mut a0: *mut (), mut a1: u64, mut a2: u64)
{
  let mut v1: *mut u64; // x0 | x8
  let mut v2: i64; // x21
  let mut v3: i64; // x22
  let mut v4: [u8; 16]; // x1:x0
  
  v2 = *((a0 as i64 + 0x108) as *mut i64);
  if *((v2 + 0x10) as *mut i64) == 0 {
    *((v2 + 0x10) as *mut u64) = 0xffffffffffffffff;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v1 != core::ptr::null_mut__ {
      *v1 = a1;
      v1[1] = a2;
      v4 = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputINtNtB1g_6result6ResultuINtNtB1M_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEL_EEE3newCs8hsSsqM5tuH_9delta_app(v1,0x10957f5b8);
      v3 = *((v2 + 0x28) as *mut i64);
      if v3 == *((v2 + 0x18) as *mut i64) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEE8grow_oneCs8hsSsqM5tuH_9delta_app(v2 + 0x18);
      }
      v1 = (*((v2 + 0x20) as *mut i64) + v3 * 0x10) as *mut u64;
      *v1 = SUB168(v4,0);
      v1[1] = SUB168(v4,8);
      *((v2 + 0x28) as *mut i64) = v3 + 1;
      *((v2 + 0x10) as *mut i64) = *((v2 + 0x10) as *mut i64) + 1;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109580010); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f18c28; symbol: __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forTReNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdNtNtBX_5delta10TimelineIdRNtNtCsbDOmPPY3Dh7_4path8abs_path7AbsPathEEB2_
// Demangled: worktree_mount::directory_name_for::<(&str, deltadb::history::HistoryId, deltadb::delta::TimelineId, &path::abs_path::AbsPath)>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forTReNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdNtNtBX_5delta10TimelineIdRNtNtCsbDOmPPY3Dh7_4path8abs_path7AbsPathEEB2_(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: i64; // x8
  let mut v2: u8; // w24 | w8
  let mut v3: u8; // w10 | w11 | w16 | w9
  let mut v4: u32; // stack - 0x10c | w22
  let mut v5: u32; // w9
  let mut v6: u32; // stack - 0x110 | w21
  let mut v7: u32; // tmp
  let mut v8: [u8; 16]; // d0 | q0 | ram 0x107e6a088 | stack - 0x180
  let mut v9: u64; // q0 | stack - 0x158
  let mut v10: u64; // d0 | stack - 0x110 | stack - 0x180 | w21 | w22 | x24 | x8
  let mut v11: u64; // d1 | stack - 0x150 | stack - 0xe0
  let mut v12: u64; // q1 | stack - 0x148 | stack - 0xd8
  let mut v13: u64; // q0 | stack - 0x158 | stack - 0xe8
  let mut v14: [u8; 16]; // q0 | stack - 0x80 | stack - 0x90 | stack - 0xa0
  let mut v15: u64; // d1 | stack - 0x150
  let mut v16: *mut u64; // x0 | x1 | x20
  let mut v17: u64; // x16 | x2
  let mut v18: u64; // x22 | x23 | x24 | x8
  let mut v19: *mut u64; // stack - 0x108 | x0 | x1 | x20
  let mut v20: u64; // q0 | stack - 0x68 | stack - 0xb0 | x2 | x21 | x22 | x23 | x24 | x8
  let mut v21: u64; // stack - 0x110 | x14 | x22 | x24 | x25
  let mut v22: *mut (); // x23 | x24
  let mut v23: u8; // stack - 0x118 | w26 | w8
  let mut v24: [u8; 16]; // d1 | q1 | ram 0x107e6a098 | stack - 0x170
  let mut v25: u64; // d0 | stack - 0x160 | stack - 0xf0 | x2 | x8
  let mut v26: u64; // q1 | stack - 0x148
  let mut v27: u64; // d0 | stack - 0x140
  let mut v28: u64; // q0 | stack - 0x138
  let mut v29: u64; // d1 | stack - 0x130
  let mut v30: u64; // q1 | stack - 0x128
  let mut v31: u64; // d2 | stack - 0x120
  let mut v32: u8; // stack - 0x118 | stack - 0xa8 | w22 | w26 | w8
  let mut v33: [u8; 7]; // stack - 0x117
  let mut v34: *mut u64; // stack - 0x108 | x0 | x1 | x20 | x8
  let mut v35: u64; // d1 | stack - 0x100 | stack - 0x170 | x9
  let mut v36: u64; // q1 | stack - 0x168 | stack - 0xf8
  let mut v37: u64; // d0 | stack - 0x100 | stack - 0x160 | stack - 0xf0 | x8 | x9
  let mut v38: u64; // d0 | stack - 0x140 | stack - 0xd0
  let mut v39: u64; // q0 | stack - 0x138 | stack - 0xc8
  let mut v40: u64; // d1 | stack - 0x130 | stack - 0xc0
  let mut v41: u64; // q1 | stack - 0x128 | stack - 0xb8
  let mut v42: u64; // d2 | stack - 0x120 | stack - 0x68 | stack - 0xb0 | x21
  let mut v43: u64; // q2 | stack - 0xa8
  let mut v44: [u8; 16]; // q0 | stack - 0x80 | stack - 0x90 | stack - 0xa0
  let mut v45: [u8; 16]; // q0 | stack - 0x80 | stack - 0x90 | stack - 0xa0
  let mut v46: u64; // stack - 0x70
  let mut v47: u64; // stack - 0x68 | stack - 0xb0 | x21
  
  v32 = 0;
  v30 = 0;
  v31 = 0;
  v28 = 0;
  v29 = 0;
  v26 = 0;
  v27 = 0;
  v9 = 0;
  v15 = 0;
  v8._0_16_ = dat_107e6a088;
  v24._0_16_ = dat_107e6a098;
  v25 = 0;
  v22 = a1[4] as *mut ();
  v20 = a1[5];
  if 0x40 <= v20 { // branch-flip
    v18 = v20 & 0x3f;
    v25 = v20 >> 6;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,v22);
    memcpy(&mut v9,(v22 as i64 + (v20 & 0x7fffffffffffffc0)) as *mut (),v18);
    v32 = v18 as u8;
    if v18 != 0x3f {
      /* kuna: unstructured goto to label_102f18cb8 */ panic!("kuna: unstructured goto to label_102f18cb8");
    }
// label_102f18d60:
    v31 = CONCAT17(0xff,v31 as [u8; 7]);
    v25 += 1;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,&mut v9,1);
    v23 = 0;
// label_102f18d84:
    v20 = a1[7];
    *((&mut v9 as i64 + v23 as u64) as *mut u64) = a1[6];
    *((&mut v15 as i64 + v23 as u64) as *mut u64) = v20;
    v20 = v23 as u64 + 0x10;
    v32 = v20 as u8;
    v10 = *a1;
    if v23 <= 0x27 {
      /* kuna: unstructured goto to label_102f18da4 */ panic!("kuna: unstructured goto to label_102f18da4");
    }
    memcpy((&mut v9 as i64 + v20) as *mut (),&mut v10,-(v23 as u64) + 0x30);
    v25 += 1;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,&mut v9,1);
    memcpy(&mut v9,(&mut v11 as i64 + -(v23 as u64)) as *mut (),v23 as u64 - 0x28);
    v2 = *(&mut a1[1] as *mut u8);
    *(&mut v8[v23] as *mut u64) = v2 as u64;
    v18 = v23 as u64 - 0x20;
    v32 = v18 as u8;
// label_102f18e88:
    if v2 & 1 == 0 {
// label_102f18f40:
      *((&mut v9 as i64 + v18) as *mut u64) = 0x14;
      v21 = v18 + 8;
      /* kuna: unstructured goto to label_102f18f4c */ panic!("kuna: unstructured goto to label_102f18f4c");
    }
// label_102f18e8c:
    v20 = 0x10;
    v21 = v18 & 0xffffffff;
    v17 = 0x40 - v21;
    v18 = 0x10 - v17;
    if 0x11 <= v17 {
      /* kuna: unstructured goto to label_102f18f70 */ panic!("kuna: unstructured goto to label_102f18f70");
    }
  }
  else {
    memcpy(&mut v9,v22,v20);
    v32 = v20 as u8;
    v18 = v20;
    if v20 == 0x3f {
      /* kuna: unstructured goto to label_102f18d60 */ panic!("kuna: unstructured goto to label_102f18d60");
    }
// label_102f18cb8:
    *((&mut v9 as i64 + v18) as *mut u8) = 0xff;
    v32 = v18 as u8 + 1;
    v23 = v32;
    if v18 <= 0x2e {
      /* kuna: unstructured goto to label_102f18d84 */ panic!("kuna: unstructured goto to label_102f18d84");
    }
    v20 = v32 as u64 - 0x30;
    v18 = v32 as u64;
    memcpy((&mut v9 as i64 + v32 as u64) as *mut (),&mut a1[6],0x40 - v18);
    v25 += 1;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,&mut v9,1);
    memcpy(&mut v9,(&mut a1[6] as i64 + (v20 & 0x7fffffffffffffc0) + (0x40 - v18)) as *mut (),v20);
    v10 = *a1;
// label_102f18da4:
    *((&mut v9 as i64 + v20) as *mut u64) = v10;
    v1 = v20 + 8;
    v32 = v1 as u8;
    v2 = *(&mut a1[1] as *mut u8);
    v21 = v2 as u64;
    v18 = v20 - 0x30;
    v10 = v21;
    if 0x30 <= v20 {
      memcpy((&mut v9 as i64 + v1) as *mut (),&mut v10,-v20 + 0x38);
      v25 += 1;
      __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,&mut v9,1);
      memcpy(&mut v9,(&mut v12 as i64 + -v20) as *mut (),v18);
      v32 = v18 as u8;
      /* kuna: unstructured goto to label_102f18e88 */ panic!("kuna: unstructured goto to label_102f18e88");
    }
    *((&mut v9 as i64 + v1) as *mut u64) = v21;
    v18 = v20 + 0x10;
    v32 = v18 as u8;
    if v2 & 1 != 0 {
      /* kuna: unstructured goto to label_102f18e8c */ panic!("kuna: unstructured goto to label_102f18e8c");
    }
    v10 = 0x14;
    v21 = v20 - 0x28;
    if v20 <= 0x27 {
      /* kuna: unstructured goto to label_102f18f40 */ panic!("kuna: unstructured goto to label_102f18f40");
    }
    memcpy((&mut v9 as i64 + v18) as *mut (),&mut v10,-v20 + 0x30);
    v25 += 1;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,&mut v9,1);
    memcpy(&mut v9,(&mut v11 as i64 + -v20) as *mut (),v21);
// label_102f18f4c:
    v32 = v21 as u8;
    v20 = 0x14;
    v21 &= 0xffffffff;
    v17 = 0x40 - v21;
    v18 = 0x14 - v17;
    if 0x15 <= v17 {
// label_102f18f70:
      memcpy((&mut v9 as i64 + v21) as *mut (),(a1 as i64 + 9) as *mut (),v20);
      v20 += v21;
      /* kuna: unstructured goto to label_102f18f84 */ panic!("kuna: unstructured goto to label_102f18f84");
    }
  }
  v22 = (a1 as i64 + 9) as *mut ();
  if v21 as i32 != 0 {
    v22 = (v22 as i64 + v17) as *mut ();
    memcpy((&mut v9 as i64 + v21) as *mut (),(a1 as i64 + 9) as *mut (),v17);
    v25 += 1;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,&mut v9,1);
    v20 = v18;
  }
  memcpy(&mut v9,v22,v20);
// label_102f18f84:
  v32 = v20 as u8;
  __RINvXs1h_NtCs82bWklYMk3w_3std4pathNtB7_4PathNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs22YO9kUvf1T_14worktree_mount12Sha256HasherEB1k_(a1[8],a1[9],v8);
  v37 = v25;
  v13 = v9;
  v11 = v15;
  v12 = v26;
  v38 = v27;
  v39 = v28;
  v40 = v29;
  v41 = v30;
  v42 = v31;
  v10 = v8._0_8_;
  v34 = v8._8_8_ as *mut u64;
  v35 = v24._0_8_;
  v36 = v24._8_8_;
  v19 = &mut v13;
  v18 = v32 as u64;
  v20 = v25 << 9 | v18 << 3;
  v20 = (v20 & 0xff00ff00ff00ff00) >> 8 | (v20 & 0xff00ff00ff00ff) << 8;
  v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
  v20 = v20 >> 0x20 | v20 << 0x20;
  *((v19 as i64 + v18) as *mut u8) = 0x80;
  v43 = CONCAT71(v33,v32);
  if (v32 != 0x3f && (bzero((&mut v13 as i64 + v18 + 1) as *mut (),v18 ^ 0x3f), 8 <= v18 ^ 0x38)) {
    v16 = v19;
    v42 = v20;
  }
  else {
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v10,v19,1);
    v14._0_16_ = ZEXT816(0);
    v46 = 0;
    v16 = v14 as *mut u64;
    v44._0_16_ = v14._0_16_;
    v45._0_16_ = v14._0_16_;
    v47 = v20;
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v10,v16,1);
  v6 = v10 as u32;
  v4 = v10._4_4_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(0xc,1) as *mut u64;
  if v16 != core::ptr::null_mut__ { // branch-flip
    v4 = (v4 & 0xff00ff00) >> 8 | (v4 & 0xff00ff) << 8;
    v5 = v4 >> 0x10 | v4 << 0x10;
    v7 = v6 & 0xff00ff;
    v6 = (v6 & 0xff00ff00) >> 8 | v7 << 8;
    v18 = (v6 & 0xff0000) as u64 | ((v7 >> 0x10) as u64) << 8;
    v21 = (((v6 & 0xffff) >> 8) as u64) << 8 | (v5 & 0xff) as u64;
    v17 = (v5 & 0xff00) as u64 | v21 << 0x10;
    v20 = v17 | v4 & 0xff;
    v3 = *(((((v20 << 0x20 | v5 as u64) >> 0x18 & 0xffffffff) >> 5 & 0x1f) + 0x107e6a0a8) as *mut u8);
    *((v16 as i64 + 0xb) as *mut u8) = *(((((v4 & 0xffff) >> 8) as u64 & 0x1f) + 0x107e6a0a8) as *mut u8);
    *((v16 as i64 + 10) as *mut u8) = v3;
    *((v16 as i64 + 9) as *mut u8) = *(((((v4 & 0xff) >> 2) as u64 & 0x1f) + 0x107e6a0a8) as *mut u8);
    v3 = *(((v17 >> 0xc & 0x1f) + 0x107e6a0a8) as *mut u8);
    *(&mut v16[1] as *mut u8) = *(((v20 >> 7 & 0x1f) + 0x107e6a0a8) as *mut u8);
    *((v16 as i64 + 7) as *mut u8) = v3;
    *((v16 as i64 + 6) as *mut u8) = *(((((v5 & 0xff) >> 1) as u64 & 0x1f) + 0x107e6a0a8) as *mut u8);
    v3 = *((((v6 & 0xffff) >> 0xb) as u64 + 0x107e6a0a8) as *mut u8);
    *((v16 as i64 + 5) as *mut u8) = *(((v21 >> 6 & 0x1f) + 0x107e6a0a8) as *mut u8);
    *((v16 as i64 + 4) as *mut u8) = v3;
    *((v16 as i64 + 3) as *mut u8) = *((((v6 & 0xff) as u64 & 0x1f) + 0x107e6a0a8) as *mut u8);
    v3 = *((((v7 >> 0x12) as u64 & 0x1f) + 0x107e6a0a8) as *mut u8);
    *((v16 as i64 + 2) as *mut u8) = *((((v18 | v6 & 0xff) >> 5 & 0x1f) + 0x107e6a0a8) as *mut u8);
    *((v16 as i64 + 1) as *mut u8) = v3;
    *(v16 as *mut u8) = *(((v18 >> 0xf & 0x1f) + 0x107e6a0a8) as *mut u8);
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v10,v16,0xc);
    v19 = v16;
    if v10 != 1 {
      *a0 = 0xc;
      a0[1] = v16 as u64;
      a0[2] = 0xc;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  }
  v37 = v35;
  v10 = 0xc;
  v35 = 0xc;
  v36 = v34 as u64;
  v34 = v19;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e6a0c8,0x11,&mut v10,0x10967f990,0x10967f1e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2ac10; symbol: __RNvCs22YO9kUvf1T_14worktree_mount10load_state
// Demangled: worktree_mount::load_state
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount10load_state(mut a0: *mut i64, mut a1: u64)
{
  let mut v1: i64; // tmp
  let mut v2: *mut *const (); // stack - 0xd8 | x22
  let mut v3: i64; // stack - 0x58 | stack - 0xd0 | x23
  let mut v4: i64; // stack - 0x68 | stack - 0xe0 | w8 | x21 | x8 | x9
  let mut v5: *mut *const (); // stack - 0xd8 | x0 | x22 | x8
  let mut v6: [u8; 8]; // stack - 0x50
  let mut v7: i64; // stack - 0x64 | stack - 0x68 | x8
  let mut v8: i64; // x9
  let mut v9: i64; // d0 | stack - 0x58 | stack - 0xa0 | stack - 0xd0 | x23
  let mut v10: *mut *const (); // q0 | stack - 0x50 | stack - 0x98 | stack - 0xc8 | x8
  let mut v11: i64; // d1 | stack - 0x90 | stack - 0xc0 | x10
  let mut v12: i64; // q1 | stack - 0x88 | stack - 0xb8
  let mut v13: i64; // d0 | d1 | stack - 0x80 | stack - 0xb0
  let mut v14: i64; // q0 | q1 | stack - 0x78 | stack - 0xa8
  let mut v15: *mut *const (); // stack - 0x60 | stack - 0xd8 | x8
  let mut v16: i64; // stack - 0x48 | stack - 0xc0 | x10
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction3sql(&mut v4);
  v1 = v4 as i64;
  if v4 == core::ptr::null_mut__ {
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v5);
    __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import4load(a0,a1);
    return;
  }
  v2 = v5;
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v4,v4,v5,_worktree_mount_schema_version_deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x1d);
  if v4 as i32 != 1 { // branch-flip
    v7 = CONCAT44(v7._4_4_,v4._4_4_);
    if 4 <= v4._4_4_ { // branch-flip
      v4 = &mut v7;
      v5 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
      v9 = 0x107e6aaa4;
      v10 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
      a0[1] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a2f0b,&mut v4);
    }
    else {
      (**(&mut v2[0x18] as *mut *mut *const ()))(&mut v4,v1,0x107e6a6fe,0x6b,8,0);
      v3 = v9;
      if v4 != 0xffffffffffffffff as *mut i64 {
        v16 = v11;
        v7 = v4 as i64;
        v15 = v5;
        v8 = *(v10 as *mut i64);
        *(v10 as *mut i64) = v8 + -1;
        if v8 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v6);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v7);
        if v7 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v7 * 0x28,8);
        }
        if v3 != 0 { // branch-flip
          __RNvCs22YO9kUvf1T_14worktree_mount16load_table_state(v1,v2);
        }
        else {
          __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import4load(&mut v4,a1);
        }
        if v4 != core::ptr::null_mut__ {
          *a0 = v4 as i64;
          a0[1] = v5 as i64;
          a0[2] = v9;
          a0[3] = v10 as i64;
          a0[4] = v11;
          a0[5] = v12;
          a0[6] = v13;
          a0[7] = v14;
          return;
        }
      }
      a0[1] = v5 as i64;
    }
  }
  else {
    a0[1] = v5 as i64;
  }
  *a0 = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2adfc; symbol: __RNvCs22YO9kUvf1T_14worktree_mount15write_mount_row
// Demangled: worktree_mount::write_mount_row
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount15write_mount_row(mut a0: u64, mut a1: *mut (), mut a2: *mut (), mut a3: *mut i64) -> i64 // early-return
{
  let mut v1: [u8; 16]; // d2 | q2 | stack - 0x168 | stack - 0x170 | stack - 0x1f7
  let mut v2: [u8; 16]; // d0 | q0 | stack - 0x108 | stack - 0x110 | stack - 0x23e | stack - 0xf0 | x1:x0
  let mut v3: u64; // stack - 0x298 | x27
  let mut v4: [u8; 16]; // q1 | stack - 0x170 | stack - 0x2b8 | stack - 0xd7 | stack - 0xd8 | stack - 0xdf | stack - 0xe0 | x22
  let mut v5: [u8; 8]; // stack - 0x278 | x20
  let mut v6: i64; // stack - 0x180 | x24
  let mut v7: u64; // stack - 0x170 | stack - 0x2b8 | x22
  let mut v8: *mut i64; // stack - 0xf0 | x26
  let mut v9: *mut u64; // stack - 0x278 | x25 | x27
  let mut v10: [u64; 2]; // stack - 0x198
  let mut v11: [u8; 9]; // stack - 0xa0
  let mut v12: u8; // stack - 0xd0
  let mut v13: *mut i64; // d0 | stack - 0x2e8 | stack - 0xf0 | x1 | x19 | x26 | x8
  let mut v14: u64; // stack - 0x2d0 | x19
  let mut v15: i64; // d0 | d1 | stack - 0x180 | x0 | x24
  let mut v16: *mut (); // stack - 0x260 | stack - 0x270 | x24
  let mut v17: *mut i64; // stack - 0x210 | stack - 0x2e8 | stack - 0xf0 | x12 | x8
  let mut v18: *mut (); // stack - 0x218 | stack - 0x228 | x26
  let mut v19: u64; // stack - 0x248 | stack - 0x258 | x20 | x28
  let mut v20: [u8; 17]; // stack - 0x71
  let mut v21: *mut (); // stack - 0x2f8 | x0 | x1 | x22 | x23 | x8
  let mut v22: i64; // stack - 0x260 | stack - 0xe0 | x0 | x23 | x8
  let mut v23: *mut i64; // x0
  let mut v24: *mut i64; // stack - 0x280 | stack - 0xe0 | stack - 0xf0 | x1 | x19
  let mut v25: u8; // w9
  let mut v26: u64; // x9
  let mut v27: u64; // stack - 0x258 | x20 | x9
  let mut v28: u64; // x9
  let mut v29: u64; // x9
  let mut v30: u64; // x9
  let mut v31: u64; // x9
  let mut v32: u64; // x9
  let mut v33: u64; // x9
  let mut v34: u8; // w10
  let mut v35: u64; // x10
  let mut v36: u64; // x10
  let mut v37: u64; // x10
  let mut v38: u64; // x10
  let mut v39: u64; // x10
  let mut v40: u64; // x10
  let mut v41: u64; // x10
  let mut v42: u64; // x10
  let mut v43: *mut (); // x13
  let mut v44: *mut (); // x13
  let mut v45: *mut (); // x13
  let mut v46: *mut (); // x13
  let mut v47: *mut (); // x13
  let mut v48: *mut (); // x13
  let mut v49: *mut (); // x13
  let mut v50: *mut (); // x13
  let mut v51: *mut (); // x13
  let mut v52: u64; // stack - 0x2d0 | x19
  let mut v53: *mut (); // stack - 0x310 | x0 | x19 | x8
  let mut v54: u8; // stack - 0x208 | stack - 0x308 | stack - 0xe8 | w20
  let mut v55: u64; // stack - 0x178 | x1 | x10 | x20 | x25
  let mut v56: i64; // stack - 0x2a0 | x0 | x20 | x28 | x8
  let mut v57: *mut (); // stack - 0x280 | x0 | x23
  let mut v58: *mut (); // stack - 0x260 | stack - 0x270 | x24
  let mut v59: *mut u64; // stack - 0x278 | stack - 0x2d8 | x25 | x27
  let mut v60: *mut u64; // stack - 0x278 | x25 | x27
  let mut v61: u64; // stack - 0x308 | x0 | x28
  let mut v62: [u8; 16]; // q1 | stack - 0xe0
  let mut v63: *mut (); // stack - 0x300 | x0 | x12
  let mut v64: *mut (); // stack - 0x2f0 | x0 | x12
  let mut v65: *mut i64; // stack - 0x2e8 | stack - 0xf0 | x12 | x8
  let mut v66: *mut (); // stack - 0x218 | stack - 0x228 | stack - 0x2e0 | x2 | x26
  let mut v67: *mut u64; // stack - 0x278 | stack - 0x2d8 | x12 | x25 | x27
  let mut v68: *mut i64; // d0 | stack - 0x2c8 | stack - 0x2e8 | stack - 0xf0 | x8
  let mut v69: u64; // q0 | stack - 0x178 | stack - 0x2c0 | x25
  let mut v70: *mut i64; // stack - 0x2a8 | stack - 0xf0 | x26
  let mut v71: i64; // d0 | stack - 0x2a0 | x0 | x20 | x28
  let mut v72: u64; // q0 | stack - 0x298 | x0 | x27
  let mut v73: u64; // d0 | ram 0x106fe7200 | stack - 0x188 | stack - 0x290 | x1 | x14
  let mut v74: *mut u64; // stack - 0x278 | stack - 0x288 | stack - 0x2d8 | x12 | x25 | x27
  let mut v75: *mut i64; // stack - 0x280 | x0 | x19 | x23
  let mut v76: [u8; 8]; // q0 | ram 0x107bba6e0 | stack - 0x278 | x20
  let mut v77: *mut i64; // stack - 0x268 | stack - 0x2f0 | stack - 0xf0 | x0 | x12 | x19
  let mut v78: *mut (); // stack - 0x260 | stack - 0x270 | x24
  let mut v79: *mut (); // stack - 0x250 | x0 | x13 | x22
  let mut v80: u64; // stack - 0x248 | stack - 0x258 | x28
  let mut v81: u8; // stack - 0x240 | w8
  let mut v82: u8; // stack - 0x23f | w9
  let mut v83: [u8; 13]; // stack - 0x23e
  let mut v84: [u8; 3]; // stack - 0x231
  let mut v85: [u8; 5]; // stack - 0x22e
  let mut v86: u8; // stack - 0x229 | w10
  let mut v87: *mut (); // stack - 0x220 | stack - 0x300 | x0 | x12
  let mut v88: *mut (); // stack - 0x218 | stack - 0x228 | x26
  let mut v89: u8; // stack - 0x208 | stack - 0x308 | stack - 0xe8 | w20 | w8
  let mut v90: i64; // d0 | d1 | stack - 0x180 | stack - 0x207
  let mut v91: u64; // q0 | q1 | stack - 0x178 | stack - 0x1ff
  let mut v92: u64; // d1 | stack - 0x160 | stack - 0x1e7 | stack - 0xc7
  let mut v93: u64; // q1 | stack - 0x158 | stack - 0x1df | stack - 0xbf
  let mut v94: u64; // d0 | stack - 0x150 | stack - 0x1d7
  let mut v95: u64; // q0 | stack - 0x148 | stack - 0x1cf
  let mut v96: u64; // d0 | d1 | stack - 0x140 | stack - 0x1c7
  let mut v97: u64; // q0 | q1 | stack - 0x138 | stack - 0x1bf
  let mut v98: u64; // d1 | d2 | stack - 0x130 | stack - 0x1b7 | stack - 0x97
  let mut v99: [u8; 7]; // stack - 0x1af
  let mut v100: u8; // stack - 0x1a8
  let mut v101: [u8; 7]; // stack - 0x1a7
  let mut v102: u64; // q0 | stack - 0x1a0
  let mut v103: u64; // stack - 0x188 | x14
  let mut v104: u64; // q0 | q1 | stack - 0x178 | x25
  let mut v105: u64; // d2 | stack - 0x170 | stack - 0x2b8 | x22
  let mut v106: u64; // q2 | stack - 0x168
  let mut v107: u64; // d1 | stack - 0x160 | stack - 0xc7
  let mut v108: u64; // q1 | stack - 0x158 | stack - 0xbf
  let mut v109: u64; // d0 | stack - 0x150
  let mut v110: u64; // q0 | stack - 0x148
  let mut v111: u64; // d0 | d1 | stack - 0x140
  let mut v112: u64; // q0 | q1 | stack - 0x138
  let mut v113: u64; // d1 | d2 | stack - 0x130 | stack - 0x97
  let mut v114: u64; // q1 | q2 | stack - 0x128 | stack - 0x1af
  let mut v115: u64; // d0 | stack - 0x110
  let mut v116: u64; // q0 | stack - 0x108
  let mut v117: u8; // stack - 0xe8 | w20
  let mut v118: [u8; 7]; // stack - 0xe7
  let mut v119: u8; // stack - 0xe0
  let mut v120: [u8; 7]; // stack - 0xdf
  let mut v121: u8; // stack - 0xd8
  let mut v122: [u8; 7]; // stack - 0xd7
  let mut v123: [u8; 7]; // stack - 0xcf
  let mut v124: u8; // stack - 0xc8
  let mut v125: u64; // d1 | stack - 0xc7
  let mut v126: u64; // q1 | stack - 0xbf
  let mut v127: i64; // d0 | stack - 0xb0
  let mut v128: i64; // q0 | stack - 0xa8
  let mut v129: u64; // d2 | stack - 0x97
  let mut v130: [u8; 7]; // stack - 0x8f
  let mut v131: u8; // stack - 0x88
  let mut v132: [u8; 7]; // stack - 0x87
  let mut v133: u64; // q1 | stack - 0x80
  
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,&mut a3[6]);
  v59 = core::ptr::null_mut__;
  v60 = a3[0xb] as *mut u64;
  v27 = v60 as i64 * 5;
  v52 = v60 as i64 * 0x14;
  if SUB168(ZEXT816(v60) * ZEXT816(0x14),8) != 0 {
    /* kuna: unstructured goto to label_102f2af08 */ panic!("kuna: unstructured goto to label_102f2af08");
  }
  if (v27 & 0x3fffffffffffffff) >> 0x3d != 0 {
    /* kuna: unstructured goto to label_102f2af08 */ panic!("kuna: unstructured goto to label_102f2af08");
  }
  v58 = a3[10] as *mut ();
  if v52 != 0 {
    /* kuna: unstructured goto to label_102f2aee0 */ panic!("kuna: unstructured goto to label_102f2aee0");
  }
  v9 = core::ptr::null_mut__;
  v21 = 0x1 as *mut ();
  v55 = v35;
  v79 = v43;
  loop {
    v57 = v21;
    v59 = v9;
    if v60 != core::ptr::null_mut__ {
      memcpy(v57,v58,v52);
      v27 = v26;
      v55 = v36;
      v79 = v44;
    }
    if a3[0xc] != -1 {
      /* kuna: unstructured goto to label_102f2af14 */ panic!("kuna: unstructured goto to label_102f2af14");
    }
    v58 = 0xffffffffffffffff as *mut ();
    v67 = v59;
// label_102f2ae94:
    v59 = v10;
    if *(&mut a3[0x19] as *mut u8) != 0x2 {
      /* kuna: unstructured goto to label_102f2af2c */ panic!("kuna: unstructured goto to label_102f2af2c");
    }
    v21 = a1;
    v66 = a2;
    v54 = 0x2;
    if *a3 == 1 {
      /* kuna: unstructured goto to label_102f2afac */ panic!("kuna: unstructured goto to label_102f2afac");
    }
// label_102f2aeb8:
    v86 = v55 as u8;
    v82 = v27 as u8;
    v52 = 0;
    a2 = a3[0x15] as *mut ();
    v61 = a0;
    if (0xfffffffffffffffe as *mut ()) <= a2 {
      /* kuna: unstructured goto to label_102f2afc8 */ panic!("kuna: unstructured goto to label_102f2afc8");
    }
    loop {
      v86 = v55 as u8;
      v82 = v27 as u8;
      a2 = a3[0x17] as *mut ();
      if 0 <= (a2 as i64) { // branch-flip
        v61 = a0;
        if a2 == core::ptr::null_mut__ {
          v63 = 0x1 as *mut ();
          /* kuna: unstructured goto to label_102f2afc8 */ panic!("kuna: unstructured goto to label_102f2afc8");
        }
        a1 = a3[0x16] as *mut ();
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v55 = 1;
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
        if v53 != core::ptr::null_mut__ {
          v63 = v53;
          memcpy(v53,a1,a2 as u64);
          v79 = v51;
          v82 = v25;
          v86 = v34;
          /* kuna: unstructured goto to label_102f2afc8 */ panic!("kuna: unstructured goto to label_102f2afc8");
        }
      }
      else {
        v55 = 0;
        a1 = v21;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v55,a2);
// label_102f2aee0:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v59 = 0x1 as *mut u64;
      v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,1) as *mut ();
      v9 = v60;
      v55 = v37;
      v79 = v45;
      v27 = v28;
      if v21 != core::ptr::null_mut__ {
        break;
      }
// label_102f2af08:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v59,v52);
      v27 = v29;
      v55 = v38;
      v79 = v46;
// label_102f2af14:
      v58 = a3[0xe] as *mut ();
      if 0 <= (v58 as i64) {
        /* kuna: unstructured goto to label_102f2affc */ panic!("kuna: unstructured goto to label_102f2affc");
      }
      v55 = 0;
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v55,v58);
// label_102f2af2c:
        v127 = a3[0x20];
        v128 = a3[0x21];
        v2._0_16_ = *(&mut a3[0x18] as *mut [u8; 16]);
        v62 = *(&mut a3[0x1a] as *mut [u8; 16]);
        v118 = SUB167(v2._0_16_,9);
        v117 = SUB161(v2._0_16_,8);
        v13 = SUB168(v2._0_16_,0);
        v122 = SUB167(v62,9);
        v121 = SUB161(v62,8);
        v120 = SUB167(v62,1);
        v119 = SUB161(v62,0);
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,&mut a3[0x22]);
        (**(a3[0x1c] as *mut *mut *const ()))(&mut v12,&mut a3[0x1f],a3[0x1d],a3[0x1e]);
        v65 = v13;
        v114 = CONCAT17(v131,v130);
        v111 = *((v59 as i64 + 0xf1) as *mut u64);
        v112 = *((v59 as i64 + 0xf9) as *mut u64);
        v113 = v129;
        *((v59 as i64 + 0x77) as *mut u64) = CONCAT71(v132,v131);
        *((v59 as i64 + 0x7f) as *mut u64) = v133;
        v106 = CONCAT17(v124,v123);
        v15 = CONCAT17(v119,v118);
        v104 = CONCAT17(v121,v120);
        v105 = CONCAT17(v12,v122);
        v107 = v125;
        v108 = v126;
        v109 = *((v59 as i64 + 0xe1) as *mut u64);
        v110 = *((v59 as i64 + 0xe9) as *mut u64);
        v27 = v30;
        v55 = v39;
        v79 = v47;
        v21 = a1;
        v66 = a2;
        v54 = v117;
        if *a3 != 1 {
          /* kuna: unstructured goto to label_102f2aeb8 */ panic!("kuna: unstructured goto to label_102f2aeb8");
        }
// label_102f2afac:
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,&mut a3[1]);
        v86 = v40 as u8;
        v82 = v31 as u8;
        v52 = 1;
        a2 = a3[0x15] as *mut ();
        v27 = v31;
        v55 = v40;
        v79 = v48;
        v61 = a0;
        if a2 <= (0xfffffffffffffffd as *mut ()) {
          break;
        }
// label_102f2afc8:
        if a3[0xf] == -1 {
          a0 = 0xffffffffffffffff;
          v81 = 0xff;
// label_102f2b0f0:
          v71 = *v59;
          v72 = v59[1];
          v96 = v111;
          v97 = v112;
          v98 = v113;
          v99 = v114 as [u8; 7];
          v102 = *((v59 as i64 + 0x7f) as *mut u64);
          v101 = ((*((v59 as i64 + 0x77) as *mut u64) as u64) >> 8) as [u8; 7];
          v100 = *((v59 as i64 + 0x77) as *mut u64) as u8;
          v94 = v109;
          v95 = v110;
          v1._8_8_ = v106;
          v1._0_8_ = v105;
          v90 = v15;
          v91 = v104;
          v92 = v107;
          v93 = v108;
          v69 = CONCAT71(v118,v117);
          v4._1_7_ = v120;
          v4[0] = v119;
          v4[8] = v121;
          v4._9_7_ = v122;
          v68 = v13;
          v73 = v103;
          v74 = v67;
          v16 = v58;
          v76._0_8_ = v60 as [u8; 8];
          v77 = v64;
          v87 = v63;
          v17 = v65;
          v2._8_8_ = v116;
          v2._0_8_ = v115;
          v83._0_13_ = SUB1613(v2._0_16_,0);
          v85 = ((*((v59 as i64 + 0x95) as *mut u64) as u64) >> 0x18) as [u8; 5];
          v84 = *((v59 as i64 + 0x95) as *mut u64) as [u8; 3];
          v13 = core::ptr::null_mut__;
          v118 = 0;
          v117 = 1;
          v120 = 0;
          v119 = 0;
          v14 = v52;
          v75 = v57;
          v78 = v58;
          v19 = a0;
          v80 = a0;
          v18 = a2;
          v88 = a2;
          v89 = v54;
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,0,1,1,1);
          *((CONCAT71(v118,v117) + CONCAT71(v120,v119)) as *mut u8) = 0x9a;
          v22 = CONCAT71(v120,v119) + 1;
          v120 = ((v22 as u64) >> 8) as [u8; 7];
          v119 = v22 as u8;
          v22 = __RINvXsy_CscrEF41KkH36_9versionedeNtB6_16VersionedUnsized16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v72,v73,&mut v13);
          if v22 != 0 {
            /* kuna: unstructured goto to label_102f2b1dc */ panic!("kuna: unstructured goto to label_102f2b1dc");
          }
          v5 = v76._0_8_;
          __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v15,&mut v13,v76._0_8_);
          if v15 != 2 {
            v22 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs22YO9kUvf1T_14worktree_mount(v15,v104);
            /* kuna: unstructured goto to label_102f2b1dc */ panic!("kuna: unstructured goto to label_102f2b1dc");
          }
          if v5 == 0 {
            /* kuna: unstructured goto to label_102f2b270 */ panic!("kuna: unstructured goto to label_102f2b270");
          }
          v56 = v5 as i64 * 0x14;
          v24 = v75;
          /* kuna: unstructured goto to label_102f2b254 */ panic!("kuna: unstructured goto to label_102f2b254");
        }
        a0 = a3[0x11];
        if 0 <= (a0 as i64) {
          if a0 != 0 { // branch-flip
            v53 = a3[0x10] as *mut ();
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            a1 = 0x1 as *mut ();
            v79 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a0,1) as *mut ();
            if v79 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_102f2aff0 */ panic!("kuna: unstructured goto to label_102f2aff0");
            }
            memcpy(v79,v53,a0);
          }
          else {
            v79 = 0x1 as *mut ();
          }
          v81 = *(&mut a3[0x12] as *mut u8);
          v82 = *((a3 as i64 + 0x91) as *mut u8);
          v115 = *((a3 as i64 + 0x92) as *mut u64);
          v116 = *((a3 as i64 + 0x9a) as *mut u64);
          *((v59 as i64 + 0x95) as *mut u64) = *((a3 as i64 + 0x9f) as *mut u64);
          v86 = *((a3 as i64 + 0xa7) as *mut u8);
          /* kuna: unstructured goto to label_102f2b0f0 */ panic!("kuna: unstructured goto to label_102f2b0f0");
        }
        a1 = core::ptr::null_mut__;
// label_102f2aff0:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a1,a0);
        v27 = v32;
        v55 = v41;
        v79 = v49;
// label_102f2affc:
        v67 = v59;
        if v58 == core::ptr::null_mut__ {
          v64 = 0x1 as *mut ();
          /* kuna: unstructured goto to label_102f2ae94 */ panic!("kuna: unstructured goto to label_102f2ae94");
        }
        v53 = a3[0xd] as *mut ();
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v55 = 1;
        v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v58,1) as *mut ();
        if v21 != core::ptr::null_mut__ {
          v64 = v21;
          memcpy(v21,v53,v58 as u64);
          v27 = v33;
          v55 = v42;
          v79 = v50;
          /* kuna: unstructured goto to label_102f2ae94 */ panic!("kuna: unstructured goto to label_102f2ae94");
        }
      }
    }
  }
  loop {
    v24 = (v24 as i64 + 0x14) as *mut ();
    v56 -= 0x14;
    if v56 == 0 {
      break;
    }
// label_102f2b254:
    v22 = __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v24,&mut v13);
    if v22 != 0 {
      /* kuna: unstructured goto to label_102f2b1dc */ panic!("kuna: unstructured goto to label_102f2b1dc");
    }
  }
// label_102f2b270:
  v24 = CONCAT71(v120,v119) as *mut i64;
  if v13 == v24 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,v24,1,1,1);
    v24 = CONCAT71(v120,v119) as *mut i64;
  }
  *((CONCAT71(v118,v117) + v24 as i64) as *mut u8) = 0xc0;
  v120 = (((v24 as i64 + 1) as u64) >> 8) as [u8; 7];
  v119 = (v24 as i64 + 1) as u8;
  v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v16,&mut v13);
  if v22 == 0 {
    v24 = CONCAT71(v120,v119) as *mut i64;
    if v13 == v24 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,v24,1,1,1);
      v24 = CONCAT71(v120,v119) as *mut i64;
    }
    *((CONCAT71(v118,v117) + v24 as i64) as *mut u8) = 0xc0;
    v24 = (v24 as i64 + 1) as *mut i64;
    v120 = ((v24 as u64) >> 8) as [u8; 7];
    v119 = SUB81(v24,0);
    if v13 == v24 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,v24,1,1,1);
      v24 = CONCAT71(v120,v119) as *mut i64;
    }
    *((CONCAT71(v118,v117) + v24 as i64) as *mut u8) = 0xc0;
    v24 = (v24 as i64 + 1) as *mut i64;
    v120 = ((v24 as u64) >> 8) as [u8; 7];
    v119 = SUB81(v24,0);
    if v89 != 0x2 { // branch-flip
      if v13 == v24 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,v24,1,1,1);
        v24 = CONCAT71(v120,v119) as *mut i64;
      }
      *((CONCAT71(v118,v117) + v24 as i64) as *mut u8) = 0x91;
      v120 = (((v24 as i64 + 1) as u64) >> 8) as [u8; 7];
      v119 = (v24 as i64 + 1) as u8;
      v22 = __RINvXs_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v17,&mut v13);
      if v22 != 0 {
        /* kuna: unstructured goto to label_102f2b1dc */ panic!("kuna: unstructured goto to label_102f2b1dc");
      }
    }
    else {
      if v13 == v24 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,v24,1,1,1);
        v24 = CONCAT71(v120,v119) as *mut i64;
      }
      *((CONCAT71(v118,v117) + v24 as i64) as *mut u8) = 0x90;
      v120 = (((v24 as i64 + 1) as u64) >> 8) as [u8; 7];
      v119 = (v24 as i64 + 1) as u8;
    }
    v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v14,&mut v13);
    if ((v22 == 0 && (v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs22YO9kUvf1T_14worktree_mount16ManagedMountRootENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB18_(&mut v18,&mut v13), v22 == 0)) && (v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs22YO9kUvf1T_14worktree_mount15directory_mount20DirectoryMountRecordENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB1a_(&mut v19,&mut v13), v22 == 0)) {
      v24 = v13;
      v22 = CONCAT71(v118,v117);
      if v13 != 0xffffffffffffffff as *mut i64 {
        v27 = CONCAT71(v120,v119);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordEBD_(&mut v14);
        v15 = 0;
        v104 = 1;
        v105 = 0;
        v120 = 0x600000;
        v119 = 0x20;
        v13 = &mut v15;
        v118 = 0x10967fd;
        v117 = 0x68;
        v56 = *((v66 as i64 + 0x20) as *mut i64);
        v55 = *((v66 as i64 + 0x28) as *mut u64);
        if __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v56 + 0x10,v55,&mut v13) != 0 { // branch-flip
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorMountNamespacedirectory_nameAbsPathBufMountRecordKey_,0x37,v20,0x10967f9d0,0x10967fd98);
        }
        else {
          v7 = v105;
          v55 = v104;
          v6 = v15;
          __RNvYNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdNtCscrEF41KkH36_9versioned9Versioned19serialize_versionedCs22YO9kUvf1T_14worktree_mount(&mut v13,v66);
          v8 = v13;
          v56 = CONCAT71(v118,v117);
          if v13 == 0xffffffffffffffff as *mut i64 {
            if v6 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v6,1);
            }
            if v24 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v24,1);
              return v56;
            }
            return v56;
          }
          v3 = CONCAT71(v120,v119);
          v2._0_16_ = *(&mut a3[0x27] as *mut [u8; 16]);
          v118 = SUB167(v2._0_16_,9);
          v117 = SUB161(v2._0_16_,8);
          v13 = SUB168(v2._0_16_,0);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
          if v23 != core::ptr::null_mut__ {
            *v23 = v13 as i64;
            v23[1] = CONCAT71(v118,v117);
            v77 = v24;
            v14 = 3;
            v68 = v6 as *mut i64;
            v69 = v55;
            v4._8_8_ = 4;
            v4._0_8_ = v7;
            v70 = v8;
            v73 = dat_106fe7200;
            v74 = dat_106fe7208 as *mut u64;
            v75 = v23;
            v76._0_16_ = dat_107bba6e0;
            v71 = v56;
            v72 = v3;
            v78 = v22 as *mut ();
            v19 = v27;
            v2._0_16_ = (**((v21 as i64 + 0x40) as *mut *mut *const ()))(v61,0x107e6a4d4,0x7f,&mut v14,4);
            if SUB168(v2._0_16_,0) == 1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs22YO9kUvf1T_14worktree_mount(&mut v14,4);
              return SUB168(v2._0_16_,8);
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs22YO9kUvf1T_14worktree_mount(&mut v14,4);
            return 0;
          }
        }
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordEBD_(&mut v14); // return-dupe
      return v22;
    }
  }
// label_102f2b1dc:
  if v13 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v118,v117),v13,1);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordEBD_(&mut v14);
  return v22;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2d1b8; symbol: __RNvCs22YO9kUvf1T_14worktree_mount19ensure_mount_tables
// Demangled: worktree_mount::ensure_mount_tables
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount19ensure_mount_tables(mut a0: u64, mut a1: *mut ()) -> i64
{
  let mut v1: u64; // stack - 0x50
  let mut v2: i64; // x0
  let mut v3: *mut *const (); // pc | x21
  let mut v4: [u8; 16]; // x1:x0
  let mut v5: u64; // stack - 0x48
  let mut v6: u64; // stack - 0x40
  let mut v7: *mut *const (); // stack - 0x38
  
  v2 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22ensure_identity_tables();
  if v2 != 0 {
    return v2;
  }
  v3 = *((a1 as i64 + 0x40) as *mut *mut *const ());
  v4 = (*v3)(a0,0x107e6a769,0x101,8,0);
  if SUB168(v4,0) == 1 {
    return SUB168(v4,8);
  }
  v6 = 0x1c;
  v7 = __RNvYNCINvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtBa_16AppTableRegistry25register_versioned_columnNtNtBe_7history10WorktreeIdE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceCs22YO9kUvf1T_14worktree_mount;
  v1 = 0;
  v5 = 0x107e6a86a;
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry8register(0x107e6a886,0x13,0x107e6a6b9,0xb,&mut v1);
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry29register_non_retaining_column(0x107e6a886,0x13,0x107e6a655,0xd);
  v6 = 0x29;
  v7 = __RNvYNCINvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtBa_16AppTableRegistry25register_versioned_columnNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceB1H_;
  v1 = 0;
  v5 = 0x107e6a899;
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry8register(0x107e6a886,0x13,0x107e6a6ed,5,&mut v1);
  v4 = (*v3)(a0,0x107e6a8c2,0xa9,8,0);
  if SUB168(v4,0) == 1 {
    return SUB168(v4,8);
  }
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry29register_non_retaining_column(0x107e6a96b,0x23,0x107e6a655,0xd);
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2d330; symbol: __RNvCs22YO9kUvf1T_14worktree_mount19inspect_mount_actor
// Demangled: worktree_mount::inspect_mount_actor
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount19inspect_mount_actor(mut a0: *mut [u8; 16], mut a1: *mut u32) // return-dupe
{
  let mut v1: *mut i64; // stack - 0x78 | x19 | x21
  let mut v2: [u8; 16]; // q0 | stack - 0x60 | stack - 0x68
  let mut v3: *mut u64; // stack - 0x80 | x19 | x8
  let mut v4: u64; // stack - 0x68
  let mut v5: *mut u64; // stack - 0x50 | x8
  let mut v6: *mut i64; // stack - 0x78 | x19 | x21 | x8
  let mut v7: u8; // stack - 0x31
  let mut v8: i64; // tmp_ldxn | x10 | x8 | x9
  let mut v9: u64; // tmp_ldxn | x12 | x8 | x9
  let mut v10: *mut u64; // stack - 0x80 | x0 | x19
  let mut v11: u64; // stack - 0x70 | x10 | x9
  let mut v12: u64; // stack - 0x60
  let mut v13: u64; // stack - 0x58 | x8
  let mut v14: u64; // stack - 0x48
  let mut v15: u64; // stack - 0x40
  
  if a1 == core::ptr::null_mut__ {
// label_102f2d3b8:
    *(*a0 as *mut u64) = 0x8000000000000000;
    return;
  }
  if *a1 & 1 == 0 {
    *(*a0 as *mut u64) = 0x8000000000000001;
    return;
  }
  v10 = *(&mut a1[4] as *mut *mut u64);
  if (v10 == 0xffffffffffffffff as *mut u64 || (v9 = *v10, v9 == 0)) {
    /* kuna: unstructured goto to label_102f2d3b8 */ panic!("kuna: unstructured goto to label_102f2d3b8");
  }
  *v10 = v9 + 1;
  if 0xffffffffffffffff <= v9 {
    (*(SoftwareBreakpoint(1,0x102f2d548) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v3 = v10;
  if __RNvMsk_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeMount10is_stopped(&mut v10[2]) & 1 != 0 { // branch-flip
    *(*a0 as *mut u64) = 0x8000000000000006;
    v9 = *v10 - 1;
    *v10 = v9;
  }
  else {
    v8 = *(v10[0x1a] as *mut i64);
    *(v10[0x1a] as *mut i64) = v8 + 1;
    if v8 < 0 {
      (*(SoftwareBreakpoint(1,0x102f2d548) as *mut *const ()))();
      return;
    }
    v1 = v10[0x1a] as *mut i64;
    v11 = v10[0x1b];
    v9 = v1[2];
    v6 = v1;
    if 0xfffffffffffffff0 <= v9 || v9 & 8 != 0 { // branch-flip
// label_102f2d420:
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&mut v1[2],0);
    }
    else {
      if v1[2] != v9 {
        /* kuna: unstructured goto to label_102f2d420 */ panic!("kuna: unstructured goto to label_102f2d420");
      }
      v1[2] = v9 + 0x10;
    }
    v9 = v1[3];
    v11 = v1[0x10];
    v8 = v9 - 0x10;
    if v9 <= 0xf {
      v8 = 3;
    }
    if 2 <= v8 { // branch-flip
      if v8 != 2 { // branch-flip
        v4 = 0;
        v12 = 1;
        v15 = 0x60000020;
        v5 = &mut v4;
        v13 = 0;
        v14 = 0x10967fd68;
        if __RNvXs2a_NtCs3D23YHuNlAj_7deltadb8worktreeNtB6_10MountErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v1[3],&mut v5) != 0 {
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorMountNamespacedirectory_nameAbsPathBufMountRecordKey_,0x37,&mut v7,0x10967f9d0,0x10967fd98); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v2._8_8_ = v12;
        v2._0_8_ = v4;
        *a0 = v2._0_16_;
        *(a0[1] as *mut u64) = v13;
      }
      else {
        *(*a0 as *mut u64) = 0x8000000000000004;
      }
    }
    else if v8 != 0 { // branch-flip
      *(*a0 as *mut u64) = 0x8000000000000003;
    }
    else {
      *(*a0 as *mut u64) = 0x8000000000000002;
    }
    v10 = &mut v1[2] as *mut u64;
    v9 = *v10;
    *v10 = v9 - 0x10;
    LORelease();
    if v9 & 0xfffffffffffffff2 != 0x12 { // branch-flip
      v8 = *v6;
      *v6 = v8 + -1;
      LORelease();
    }
    else {
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v10);
      v8 = *v6;
      *v6 = v8 + -1;
      LORelease();
    }
    if v8 != 1 {
      v9 = *v3;
      *v3 = v9 - 1;
      if v9 - 1 != 0 {
        return;
      }
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountE9drop_slowBH_(&mut v3); // return-dupe
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StateNtNtCs3D23YHuNlAj_7deltadb8worktree11MountStatusEEE9drop_slowB2K_(&mut v6);
    v9 = *v3 - 1;
    *v3 = v9;
  }
  if v9 != 0 {
    return;
  }
  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountE9drop_slowBH_(&mut v3);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2d5c0; symbol: __RNvCs22YO9kUvf1T_14worktree_mount19write_state_changes
// Demangled: worktree_mount::write_state_changes
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount19write_state_changes(mut a0: u64, mut a1: *mut (), mut a2: *mut i64, mut a3: *mut i64) -> *mut i64 // return-dupe
{
  let mut v1: u32; // w8
  let mut v2: i32; // tmp
  let mut v3: u64; // q0 | ram 0x106fe7208 | stack - 0x108 | stack - 0x128
  let mut v4: u64; // q0 | ram 0x106fe7208 | stack - 0x128
  let mut v5: i64; // stack - 0xa8 | stack - 0xe8 | x25
  let mut v6: [u8; 16]; // d0 | q0 | stack - 0x90 | x24 | x8
  let mut v7: [u8; 16]; // d0 | q0 | q1 | ram 0x106fe7200 | ram 0x106fe7208 | stack - 0x108 | stack - 0x110 | stack - 0x128 | stack - 0x130 | stack - 0xa8 | stack - 0xe8 | stack - 0xf0 | x1 | x25 | x8
  let mut v8: *mut i64; // stack - 0xa0 | stack - 0xe0 | x0 | x26 | x8
  let mut v9: *mut i64; // stack - 0xc0 | x8
  let mut v10: [u8; 9]; // stack - 0x69
  let mut v11: *mut i64; // stack - 0x100 | x0 | x1 | x10 | x12 | x21 | x24 | x26 | x27 | x9
  let mut v12: *mut (); // x1
  let mut v13: u64; // x2 | x27 | x8
  let mut v14: *mut *const (); // pc | stack - 0xf8 | x8
  let mut v15: i64; // d0 | x2 | x22 | x24 | x25 | x8 | x9
  let mut v16: *mut (); // x8
  let mut v17: u64; // x8 | x9
  let mut v18: *mut i64; // stack - 0xa0 | x0 | x26 | x9
  let mut v19: *mut i64; // stack - 0x100 | x10 | x12 | x21 | x26 | x27 | x9
  let mut v20: u8; // b0 | d0 | h0 | h1 | s0 | w10
  let mut v21: *mut i64; // x0 | x10 | x26
  let mut v22: u64; // x10 | x3
  let mut v23: u64; // x10 | x11
  let mut v24: u64; // x11 | x13
  let mut v25: u64; // x12 | x25
  let mut v26: u8; // b0 | d0 | h0 | s0 | w13 | w21
  let mut v27: u64; // x14
  let mut v28: u64; // x22 | x23 | x28
  let mut v29: *mut i64; // x20 | x22 | x23 | x26 | x27
  let mut v30: i64; // x20 | x22 | x25 | x28
  let mut v31: i64; // d0 | stack - 0xa8 | stack - 0xe8 | x1 | x25 | x28 | x8 | x9
  let mut v32: i64; // d0 | x1 | x8 | x9
  let mut v33: u64; // d0 | d1 | ram 0x106fe7200 | stack - 0x110 | stack - 0x130
  let mut v34: u64; // d0 | d1 | ram 0x106fe7200 | stack - 0x130 | stack - 0x98 | stack - 0xd8 | x19
  let mut v35: u8; // h1 | s1
  let mut v36: u8; // s1
  let mut v37: u8; // d1 | s1
  let mut v38: u8; // d1
  let mut v39: u8; // d1
  let mut v40: u8; // d1
  let mut v41: u8; // d1
  let mut v42: [u8; 16]; // q0 | ram 0x10776b700 | stack - 0x120 | stack - 0xd8 | x1:x0
  let mut v43: [u8; 16]; // x1:x0
  let mut v44: [u8; 16]; // q0 | ram 0x10776b700 | stack - 0x120 | stack - 0x98 | stack - 0xd8 | x19 | x8
  let mut v45: u64; // stack - 0x90 | stack - 0xc8 | x1 | x21 | x8
  let mut v46: u64; // stack - 0x80 | stack - 0xb8 | x9
  let mut v47: *mut i64; // stack - 0xa0 | x26
  let mut v48: u64; // stack - 0x98 | stack - 0xd8 | x19
  let mut v49: u64; // stack - 0x80 | x9
  
  v30 = a2[3];
  v14 = *((a1 as i64 + 0x40) as *mut *mut *const ());
  if v30 != 0 {
    v29 = *a2 as *mut i64;
    v19 = &mut v29[1];
    v31 = *v29;
    v28 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
    loop {
      while v28 == 0 {
        v11 = &mut v19[1];
        v31 = *v19;
        v29 = &mut v29[-0x178];
        v28 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
        v19 = v11;
      }
      v13 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
      v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
      v2 = ((LZCOUNT(v13 >> 0x20 | v13 << 0x20) as u64) >> 3) as i32;
      if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBQ_(a3,&mut v29[-v2 as i64 * 0x2f + -0x2f]) & 1 == 0 {
        v5 = 0;
        v47 = 0x1 as *mut i64;
        v48 = 0;
        v49 = 0x60000020;
        v6._8_8_ = 0x10967fd68;
        v6._0_8_ = &mut v5 as u64;
        v15 = v29[-v2 as i64 * 0x2f + -0x2b];
        v31 = v29[-v2 as i64 * 0x2f + -0x2a];
        if __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v15 + 0x10,v31,v6) != 0 {
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorMountNamespacedirectory_nameAbsPathBufMountRecordKey_,0x37,v10,0x10967f9d0,0x10967fd98);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v34 = v48;
        v18 = v47;
        v31 = v5;
        __RNvYNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdNtCscrEF41KkH36_9versioned9Versioned19serialize_versionedCs22YO9kUvf1T_14worktree_mount(v6,&mut v29[-v2 as i64 * 0x2f + -0x2f]);
        v11 = v6._8_8_ as *mut i64;
        if v6._0_8_ != 0xffffffffffffffff { // branch-flip
          v7._8_8_ = v31;
          v7._0_8_ = 3;
          v8 = v18;
          v44._8_8_ = 4;
          v44._0_8_ = v34;
          v45 = v6._0_8_;
          v9 = v6._8_8_ as *mut i64;
          v46 = v49;
          v42 = (*v14)(a0,0x107e6a553,0x50,v7,2);
          v11 = SUB168(v42,8);
          if SUB168(v42,0) & 1 == 0 {
            if 3 <= (v7._0_8_ as u64) {
              if (v7._0_8_ != 3 && (v7._8_8_ == -1)) {
                v31 = *v8;
                *v8 = v31 + -1;
                if v31 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
                }
              }
              else if v7._8_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7._8_8_,1);
              }
            }
            if 3 <= (v44._8_8_ as u64) {
              if (v44._8_8_ != 3 && (v45 == 0xffffffffffffffff)) {
                v31 = *v9;
                *v9 = v31 + -1;
                if v31 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v9);
                }
              }
              else if v45 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v45,1);
              }
            }
            /* kuna: unstructured goto to label_102f2d63c */ panic!("kuna: unstructured goto to label_102f2d63c");
          }
          if 3 <= (v7._0_8_ as u64) {
            if (v7._0_8_ != 3 && (v7._8_8_ == -1)) {
              v31 = *v8;
              *v8 = v31 + -1;
              if v31 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
              }
            }
            else if v7._8_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7._8_8_,1);
            }
          }
          if 3 <= (v44._8_8_ as u64) {
            if (v44._8_8_ != 3 && (v45 == 0xffffffffffffffff)) {
              v31 = *v9;
              *v9 = v31 + -1;
              if v31 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v9);
                if v11 != core::ptr::null_mut__ {
                  return v11;
                }
                /* kuna: unstructured goto to label_102f2d63c */ panic!("kuna: unstructured goto to label_102f2d63c");
              }
            }
            else if v45 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v45,1);
            }
          }
        }
        else if v31 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v31,1);
        }
        if v11 != core::ptr::null_mut__ {
          return v11;
        }
      }
// label_102f2d63c:
      v28 = v28 - 1 & v28;
      v30 -= 1;
      if !(v30 != 0) {
        break;
      }
    }
  }
  v30 = a3[3];
  if v30 != 0 {
    v29 = *a3 as *mut i64;
    v19 = &mut v29[1];
    v31 = *v29;
    v28 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
    loop {
      while v28 == 0 {
        v11 = &mut v19[1];
        v31 = *v19;
        v29 = &mut v29[-0x178];
        v28 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
        v19 = v11;
      }
      v13 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
      v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
      v2 = ((LZCOUNT(v13 >> 0x20 | v13 << 0x20) as u64) >> 3) as i32;
      v11 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBQ_(a2,&mut v29[-v2 as i64 * 0x2f + -0x2f]) as *mut i64;
      if (((v11 != core::ptr::null_mut__ && (v13 = v11[8], v13 == v29[-v2 as i64 * 0x2f + -0x21])) && (v12 = v29[-v2 as i64 * 0x2f + -0x22] as *mut (), v16 = v11[7] as *mut (), memcmp(v16,v12,v13) == 0)) && (v31 = v11[0xb], v31 == v29[-v2 as i64 * 0x2f + -0x1e])) {
        if v31 != 0 {
          v18 = v29[-v2 as i64 * 0x2f + -0x1f] as *mut i64;
          v21 = v11[10] as *mut i64;
          loop {
            if (*v21 != *v18 || v21[1] != v18[1]) || *(&mut v21[2] as *mut i32) != *(&mut v18[2] as *mut i32) {
              /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
            }
            v18 = (v18 as i64 + 0x14) as *mut i64;
            v21 = (v21 as i64 + 0x14) as *mut i64;
            v31 -= 1;
            if !(v31 != 0) {
              break;
            }
          }
        }
        if v11[0x28] != v29[-v2 as i64 * 0x2f + -1] || v11[0x27] != v29[-v2 as i64 * 0x2f + -2] {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if v11[0xc] != -1 {
          if v29[-v2 as i64 * 0x2f + -0x1d] != -1 {
            v31 = v11[0xd];
            v32 = v11[0xe];
            v15 = v29[-v2 as i64 * 0x2f + -0x1c];
            v22 = v29[-v2 as i64 * 0x2f + -0x1b];
            if __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v31,v32,v15,v22) != 0 {
              /* kuna: unstructured goto to label_102f2da00 */ panic!("kuna: unstructured goto to label_102f2da00");
            }
          }
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if v29[-v2 as i64 * 0x2f + -0x1d] != -1 {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
// label_102f2da00:
        if *(&mut v11[0x19] as *mut u8) != 0x2 {
          if (*(&mut v29[-v2 as i64 * 0x2f + -0x10] as *mut u8) != 0x2 && (__RNvXs2_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs22YO9kUvf1T_14worktree_mount(&mut v11[0x18],&mut v29[-v2 as i64 * 0x2f + -0x11]) != 0)) {
            /* kuna: unstructured goto to label_102f2da3c */ panic!("kuna: unstructured goto to label_102f2da3c");
          }
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if *(&mut v29[-v2 as i64 * 0x2f + -0x10] as *mut u8) != 0x2 {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
// label_102f2da3c:
        v1 = *(&mut v29[-v2 as i64 * 0x2f + -0x29] as *mut u32);
        if *v11 == 1 {
          if (v1 & 1 != 0 && (__RNvXsB_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs22YO9kUvf1T_14worktree_mount(&mut v11[1],&mut v29[-v2 as i64 * 0x2f + -0x28]) != 0)) {
            /* kuna: unstructured goto to label_102f2da70 */ panic!("kuna: unstructured goto to label_102f2da70");
          }
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if v1 & 1 != 0 {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
// label_102f2da70:
        v15 = v11[0x15];
        v31 = v29[-v2 as i64 * 0x2f + -0x14];
        if v15 == -2 {
          if v31 == -2 {
            /* kuna: unstructured goto to label_102f2da88 */ panic!("kuna: unstructured goto to label_102f2da88");
          }
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if (v31 == -2 || ((v15 != -1) != (v31 != -1))) {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if (v15 != -1 && (v31 != -1)) {
          v31 = v11[0x16];
          v32 = v11[0x17];
          v15 = v29[-v2 as i64 * 0x2f + -0x13];
          v22 = v29[-v2 as i64 * 0x2f + -0x12];
          if __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v31,v32,v15,v22) == 0 {
            /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
          }
        }
// label_102f2da88:
        v13 = v11[0xf];
        v17 = v29[-v2 as i64 * 0x2f + -0x1a];
        if (v13 != 0xffffffffffffffff && (v17 != 0xffffffffffffffff)) {
          if __RNvXs1_NtCs22YO9kUvf1T_14worktree_mount15directory_mountNtB5_20DirectoryMountRecordNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v11[0xf],&mut v29[-v2 as i64 * 0x2f + -0x1a]) & 1 == 0 {
            /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
          }
        }
        else if v17 & v13 != 0xffffffffffffffff {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
      }
      else {
// label_102f2db0c:
        if *(&mut v29[-v2 as i64 * 0x2f + -0x10] as *mut u8) != 0x2 {
          v6._0_16_ = *(&mut v29[-v2 as i64 * 0x2f + -9] as *mut [u8; 16]);
          v7._0_16_ = *(&mut v29[-v2 as i64 * 0x2f + -2] as *mut [u8; 16]);
          v11 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(a0,a1,v6,v7) as *mut i64;
          if v11 != core::ptr::null_mut__ {
            return v11;
          }
        }
        v11 = __RNvCs22YO9kUvf1T_14worktree_mount15write_mount_row(a0,a1,&mut v29[-v2 as i64 * 0x2f + -0x2f],&mut v29[-v2 as i64 * 0x2f + -0x29]) as *mut i64;
        if v11 != core::ptr::null_mut__ {
          return v11;
        }
      }
      v28 = v28 - 1 & v28;
      v30 -= 1;
      if !(v30 != 0) {
        break;
      }
    }
  }
  v4 = dat_106fe7208;
  v34 = dat_106fe7200;
  v19 = a2[4] as *mut i64;
  v30 = a2[7];
  v29 = a3[4] as *mut i64;
  if v30 != 0 { // branch-flip
    v18 = &mut v19[1];
    v31 = *v19;
    v28 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
    v31 = a3[7];
    v13 = a3[5];
    v11 = v19;
    v15 = v30;
    loop {
      while v28 == 0 {
        v21 = &mut v18[1];
        v32 = *v18;
        v11 = &mut v11[-0x11];
        v28 = CONCAT17(-(0 <= v32),CONCAT16(-(b'\0' <= (((v32 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v32 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v32 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v32 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v32 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v32 as u64) >> 8) as u8)),-(b'\0' <= (v32 as u8))))))))) & 0x8080808080808080;
        v18 = v21;
      }
      v17 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
      v17 = (v17 & 0xffff0000ffff0000) >> 0x10 | (v17 & 0xffff0000ffff) << 0x10;
      v17 = (LZCOUNT(v17 >> 0x20 | v17 << 0x20) as u64) >> 3;
      if v31 != 0 {
        v32 = 0;
        v22 = *((v11 as i64 + v17 * -0x11 + -0x11) as *mut i64);
        v23 = *((v11 as i64 + v17 * -0x11 + -9) as *mut u64);
        v25 = (v23 ^ (((v22 * 0x517cc1b727220a95) as u64) >> 0x3b | v22 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v26 = (v25 >> 0x39) as u8;
        loop {
          v25 &= v13;
          v33 = *((v29 as i64 + v25) as *mut u64);
          v20 = ((v33 as u64) >> 8) as u8;
          v35 = ((v33 as u64) >> 0x10) as u8;
          v36 = ((v33 as u64) >> 0x18) as u8;
          v37 = ((v33 as u64) >> 0x20) as u8;
          v38 = ((v33 as u64) >> 0x28) as u8;
          v39 = ((v33 as u64) >> 0x30) as u8;
          v40 = ((v33 as u64) >> 0x38) as u8;
          v24 = CONCAT17(-(v40 == v26),CONCAT16(-(v39 == v26),CONCAT15(-(v38 == v26),CONCAT14(-(v37 == v26),CONCAT13(-(v36 == v26),CONCAT12(-(v35 == v26),CONCAT11(-(v20 == v26),-(v33 as u8 == v26)))))))) & 0x8080808080808080;
          while v24 != 0 {
            v27 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
            v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
            v27 = v25 + ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) & v13;
            if v23 == *((v29 as i64 + v27 * -0x11 + -9) as *mut u64) && v22 == *((v29 as i64 + v27 * -0x11 + -0x11) as *mut i64) {
              /* kuna: unstructured goto to label_102f2dd38 */ panic!("kuna: unstructured goto to label_102f2dd38");
            }
            v24 = v24 - 1 & v24;
          }
          if NEON_umaxv(CONCAT17(-(v40 == 0xff),CONCAT16(-(v39 == 0xff),CONCAT15(-(v38 == 0xff),CONCAT14(-(v37 == 0xff),CONCAT13(-(v36 == 0xff),CONCAT12(-(v35 == 0xff),CONCAT11(-(v20 == 0xff),-(v33 as u8 == 0xff)))))))),1) & 1 != 0 {
            break;
          }
          v32 += 8;
          v25 += v32;
        }
      }
      v6._0_16_ = *((v11 as i64 + v17 * -0x11 + -0x11) as *mut [u8; 16]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
      if v21 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
      }
      *v21 = v6._0_8_;
      v21[1] = v6._8_8_;
      v7._8_8_ = v4;
      v7._0_8_ = v34;
      v8 = v21;
      v44._0_8_ = 0x10;
      v42 = (*v14)(a0,_DELETE_FROM_app_repository_checkout_preferences_WHERE_repository_id____mount_relative_path_should_have_a_final_componentgit_dir_component_should_be_a_valid_relative_pathallocation_directory_has_a_nameallocation_name_is_a_valid_path_componentmount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x47,v7,1);
      if 3 <= (v7._0_8_ as u64) {
        if (v7._0_8_ != 3 && (v7._8_8_ == -1)) {
          v32 = *v8;
          *v8 = v32 + -1;
          if v32 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
          }
        }
        else if v7._8_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7._8_8_,1);
        }
      }
      if (SUB168(v42,0) == 1 && (SUB168(v42,8) != core::ptr::null_mut__)) {
        return SUB168(v42,8);
      }
// label_102f2dd38:
      v28 = v28 - 1 & v28;
      v15 -= 1;
      v33 = dat_106fe7200;
      v3 = dat_106fe7208;
      v42 = dat_10776b700;
      if !(v15 != 0) {
        break;
      }
    }
  }
  else {
    v31 = a3[7];
    v33 = dat_106fe7200;
    v3 = dat_106fe7208;
    v42 = dat_10776b700;
  }
  if v31 == 0 {
    dat_106fe7200 = v33;
    dat_106fe7208 = v3;
    dat_10776b700 = v42;
    return core::ptr::null_mut__;
  }
  dat_10776b700 = v42;
  v13 = a2[5];
  v11 = &mut v29[1];
  v15 = *v29;
  v28 = CONCAT17(-(0 <= v15),CONCAT16(-(b'\0' <= (((v15 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v15 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v15 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v15 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v15 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v15 as u64) >> 8) as u8)),-(b'\0' <= (v15 as u8))))))))) & 0x8080808080808080;
  dat_106fe7208 = v3;
  dat_106fe7200 = v33;
  loop {
    while v28 == 0 {
      v18 = &mut v11[1];
      v15 = *v11;
      v29 = &mut v29[-0x11];
      v28 = CONCAT17(-(0 <= v15),CONCAT16(-(b'\0' <= (((v15 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v15 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v15 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v15 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v15 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v15 as u64) >> 8) as u8)),-(b'\0' <= (v15 as u8))))))))) & 0x8080808080808080;
      v11 = v18;
    }
    v17 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
    v17 = (v17 & 0xffff0000ffff0000) >> 0x10 | (v17 & 0xffff0000ffff) << 0x10;
    v17 = (LZCOUNT(v17 >> 0x20 | v17 << 0x20) as u64) >> 3;
    v15 = *((v29 as i64 + v17 * -0x11 + -0x11) as *mut i64);
    v25 = *((v29 as i64 + v17 * -0x11 + -9) as *mut u64);
    v26 = *((v29 as i64 + v17 * -0x11 + -1) as *mut u8);
    if v30 != 0 {
      v32 = 0;
      v17 = (v25 ^ (((v15 * 0x517cc1b727220a95) as u64) >> 0x3b | v15 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v20 = (v17 >> 0x39) as u8;
      loop {
        v17 &= v13;
        v34 = *((v19 as i64 + v17) as *mut u64);
        v35 = ((v34 as u64) >> 8) as u8;
        v36 = ((v34 as u64) >> 0x10) as u8;
        v37 = ((v34 as u64) >> 0x18) as u8;
        v38 = ((v34 as u64) >> 0x20) as u8;
        v39 = ((v34 as u64) >> 0x28) as u8;
        v40 = ((v34 as u64) >> 0x30) as u8;
        v41 = ((v34 as u64) >> 0x38) as u8;
        v23 = CONCAT17(-(v41 == v20),CONCAT16(-(v40 == v20),CONCAT15(-(v39 == v20),CONCAT14(-(v38 == v20),CONCAT13(-(v37 == v20),CONCAT12(-(v36 == v20),CONCAT11(-(v35 == v20),-(v34 as u8 == v20)))))))) & 0x8080808080808080;
        while v23 != 0 {
          v24 = (v23 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v23 >> 7 & 0xff00ff00ff00ff) << 8;
          v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
          v24 = v17 + ((LZCOUNT(v24 >> 0x20 | v24 << 0x20) as u64) >> 3) & v13;
          if v25 == *((v19 as i64 + v24 * -0x11 + -9) as *mut u64) && v15 == *((v19 as i64 + v24 * -0x11 + -0x11) as *mut i64) {
            if *((v19 as i64 + v24 * -0x11 + -1) as *mut u8) == v26 {
              /* kuna: unstructured goto to label_102f2ddc4 */ panic!("kuna: unstructured goto to label_102f2ddc4");
            }
            /* kuna: unstructured goto to label_102f2dec0 */ panic!("kuna: unstructured goto to label_102f2dec0");
          }
          v23 = v23 - 1 & v23;
        }
        if NEON_umaxv(CONCAT17(-(v41 == 0xff),CONCAT16(-(v40 == 0xff),CONCAT15(-(v39 == 0xff),CONCAT14(-(v38 == 0xff),CONCAT13(-(v37 == 0xff),CONCAT12(-(v36 == 0xff),CONCAT11(-(v35 == 0xff),-(v34 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v32 += 8;
        v17 += v32;
      }
    }
// label_102f2dec0:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
    if v18 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
    }
    *v18 = v15;
    v18[1] = v25;
    v7._8_8_ = v3;
    v7._0_8_ = v33;
    v8 = v18;
    v44._0_16_ = v42;
    v45 = v26 as u64;
    v43 = (*v14)(a0,_INSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x81,v7,2);
    if 3 <= (v7._0_8_ as u64) {
      if (v7._0_8_ != 3 && (v7._8_8_ == -1)) {
        v15 = *v8;
        *v8 = v15 + -1;
        if v15 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
        }
      }
      else if v7._8_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7._8_8_,1);
      }
    }
    if 3 <= (v44._8_8_ as u64) {
      if (v44._8_8_ != 3 && (v45 == 0xffffffffffffffff)) {
        v15 = *v9;
        *v9 = v15 + -1;
        if v15 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v9);
        }
      }
      else if v45 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v45,1);
      }
    }
    if (SUB168(v43,0) == 1 && (SUB168(v43,8) != core::ptr::null_mut__)) {
      return SUB168(v43,8);
    }
// label_102f2ddc4:
    v28 = v28 - 1 & v28;
    v31 -= 1;
    if v31 == 0 {
      return core::ptr::null_mut__;
    }
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2e034; symbol: __RNvCs22YO9kUvf1T_14worktree_mount20escape_ref_component
// Demangled: worktree_mount::escape_ref_component
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount20escape_ref_component(mut a0: *mut i64, mut a1: *mut u8, mut a2: i64)
{
  let mut v1: u8; // stack - 0x89 | w25
  let mut v2: i64; // stack - 0x88 | x25
  let mut v3: *mut (); // stack - 0x80 | x26
  let mut v4: u64; // stack - 0x78 | x27
  let mut v5: u8; // stack - 0x89 | w25
  let mut v6: i64; // stack - 0x88 | x25
  let mut v7: *mut u8; // stack - 0x70 | x8
  let mut v8: i64; // d0 | stack - 0xa8 | x1 | x20 | x8
  let mut v9: i64; // stack - 0xa0 | x0 | x24
  let mut v10: *mut i64; // x8
  let mut v11: *mut u8; // x21
  let mut v12: u64; // x22
  let mut v13: i64; // stack - 0x98 | x22
  let mut v14: i64; // q0 | stack - 0xa0 | x0 | x24
  let mut v15: i64; // stack - 0x98 | x22 | x8
  let mut v16: *mut (); // stack - 0x80 | x26
  let mut v17: u64; // stack - 0x78 | x27
  let mut v18: *mut *const (); // stack - 0x68
  
  if 0 <= a2 {
    /* kuna: unstructured goto to label_102f2e06c */ panic!("kuna: unstructured goto to label_102f2e06c");
  }
  v12 = 0;
  loop {
    a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v12,a2) as *mut u8;
    a0 = v10;
// label_102f2e06c:
    if a2 == 0 {
      v8 = 0;
      v14 = 1;
      v15 = 0;
      /* kuna: unstructured goto to label_102f2e1b4 */ panic!("kuna: unstructured goto to label_102f2e1b4");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = 1;
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
    if !(v9 == 0) {
      break;
    }
  }
  v13 = 0;
  v14 = v9;
  v15 = 0;
  v8 = a2;
  loop {
    v11 = &mut a1[1];
    v1 = *a1;
    v5 = v1;
    if ((10 <= v1 as u32 - 0x30 && 0x1a <= (v1 & 0xffffffdf) - 0x41 && (v1 != 0x2d)) && (v1 != 0x5f)) {
      v7 = &mut v5;
      v18 = __RNvXse_NtNtCs8Mbv00yxnRz_4core3fmt3numhNtB7_8LowerHex3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v6,0x107e6a98e,&mut v7);
      v4 = v17;
      v3 = v16;
      v2 = v6;
      if v17 <= ((v8 - v13) as u64) { // branch-flip
        if v17 != 0 {
          /* kuna: unstructured goto to label_102f2e13c */ panic!("kuna: unstructured goto to label_102f2e13c");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v8,v13,v17,1,1);
        v13 = v15;
        v9 = v14;
// label_102f2e13c:
        memcpy((v9 + v13) as *mut (),v3,v4);
      }
      v13 += v4;
      v15 = v13;
      if v2 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
      }
    }
    else {
      if v8 == v13 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v8,v13,1,1,1);
      }
      *((v14 + v13) as *mut u8) = v1;
      v13 += 1;
      v9 = v14;
      v15 = v13;
    }
    a2 -= 1;
    a1 = v11;
    if a2 == 0 {
// label_102f2e1b4:
      *a0 = v8;
      a0[1] = v14;
      a0[2] = v15;
      return;
    }
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2e1e4; symbol: __RNvCs22YO9kUvf1T_14worktree_mount22get_or_allocate_record
// Demangled: worktree_mount::get_or_allocate_record
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount22get_or_allocate_record(mut a0: *mut u64, mut a1: *mut i64, mut a2: *mut i64, mut a3: *mut i64, mut a4: *mut i64, mut a5: u64, mut a6: u64, mut a7: *mut u8, mut a8: *mut u64, mut a9: *mut i64) // return-dupe x4
{
  let mut v1: *mut i64; // stack - 0x1a0 | stack - 0x1b0 | stack - 0x500 | x21 | x24
  let mut v2: u8; // w8
  let mut v3: u64; // tmp
  let mut v4: i32; // tmp
  let mut v5: *mut i64; // stack + 0x0 | x24 | x26
  let mut v6: u64; // stack - 0x338 | x27
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x1c0 | stack - 0x340 | stack - 0x4a0 | x1 | x27
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x488 | stack - 0x498 | stack - 0x4d0 | stack - 0x4f0 | x0 | x1 | x20 | x25 | x26 | x27 | x9
  let mut v9: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x340 | x0 | x1 | x27 | x8
  let mut v10: i64; // stack - 0x488 | x0
  let mut v11: i64; // d0 | stack - 0x1f0 | x0
  let mut v12: [i64; 3]; // stack - 0x4f8 | stack - 0x78 | x25
  let mut v13: [u8; 24]; // stack - 0x4b8
  let mut v14: bool; // tmpzr | zr
  let mut v15: i64; // stack - 0x1c0 | stack - 0x340 | stack - 0x4f0 | tmp_ldxn | x0 | x1 | x25 | x26 | x8
  let mut v16: *mut (); // x0
  let mut v17: u64; // x0 | x27
  let mut v18: u64; // x1 | x24
  let mut v19: *mut i64; // x20 | x23
  let mut v20: *mut i64; // x23
  let mut v21: *mut i64; // x23
  let mut v22: i64; // stack - 0x1c0 | x0 | x25
  let mut v23: *mut (); // q0 | stack - 0x1b8 | stack - 0x498 | x27
  let mut v24: *mut i64; // stack - 0x1b0 | stack - 0x478 | stack - 0x490 | x28 | x8
  let mut v25: i64; // d0
  let mut v26: [u8; 16]; // x1:x0
  let mut v27: i64; // stack - 0x4f8 | x25
  let mut v28: *mut i64; // stack - 0x1b0 | stack - 0x330 | stack - 0x478 | stack - 0x490 | x28 | x8
  let mut v29: u64; // stack - 0x480
  let mut v30: *mut i64; // stack - 0x478 | x8
  let mut v31: u64; // d0 | stack - 0x458 | stack - 0x4a0
  let mut v32: u64; // q0 | stack - 0x450 | stack - 0x498
  let mut v33: *mut i64; // stack - 0x1b0 | stack - 0x448 | stack - 0x478 | stack - 0x490 | x28 | x8
  let mut v34: u64; // stack - 0x440
  let mut v35: u64; // stack - 0x438
  let mut v36: u64; // stack - 0x430
  let mut v37: i64; // d0 | stack - 0x428
  let mut v38: i64; // q0 | stack - 0x420
  let mut v39: i64; // stack - 0x418 | x9
  let mut v40: u64; // stack - 0x410
  let mut v41: u64; // d0 | stack - 0x3e0
  let mut v42: u64; // q0 | stack - 0x3d8
  let mut v43: u64; // stack - 0x3d0 | x10
  let mut v44: i64; // d0 | stack - 0x3c8
  let mut v45: i64; // q0 | stack - 0x3c0
  let mut v46: i64; // d1 | stack - 0x3b8
  let mut v47: i64; // q1 | stack - 0x3b0
  let mut v48: i64; // d0 | stack - 0x3a8
  let mut v49: i64; // q0 | stack - 0x3a0
  let mut v50: i64; // d1 | stack - 0x398
  let mut v51: i64; // q1 | stack - 0x390
  let mut v52: i64; // d0 | stack - 0x388
  let mut v53: i64; // q0 | stack - 0x380
  let mut v54: i64; // d1 | stack - 0x378
  let mut v55: i64; // q1 | stack - 0x370
  let mut v56: i64; // d0 | stack - 0x368
  let mut v57: i64; // q0 | stack - 0x360
  let mut v58: i64; // stack - 0x358 | x8
  let mut v59: i64; // d0 | stack - 0x350
  let mut v60: i64; // q0 | stack - 0x348
  let mut v61: *mut i64; // stack - 0x1b0 | stack - 0x330 | x2 | x8
  let mut v62: i64; // q0 | stack - 0x1e8 | x1
  let mut v63: [u8; 16]; // q1 | stack - 0x1e0
  let mut v64: [u8; 16]; // q0 | stack - 0x1d0
  let mut v65: *mut i64; // d1 | stack - 0x1b0 | stack - 0x478 | stack - 0x490 | stack - 0x500 | x10 | x21 | x28 | x8
  let mut v66: *mut *const (); // q1 | stack - 0x1a8
  let mut v67: [u8; 16]; // q0 | stack - 0x1a0
  let mut v68: [u8; 16]; // q1 | stack - 0x190
  let mut v69: *mut i64; // d0 | stack - 0x180 | stack - 0x4c0 | x10 | x11 | x3 | x9
  let mut v70: *mut *const (); // q0 | stack - 0x178
  let mut v71: *mut i64; // d1 | stack - 0x170 | x2 | x22
  let mut v72: *mut *const (); // q1 | stack - 0x168
  let mut v73: i64; // d0 | stack - 0x160
  let mut v74: i64; // q0 | stack - 0x158
  let mut v75: i64; // stack - 0x150 | x8
  
  v5 = a9;
  v15 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBQ_();
  if v15 == 0 {
    if 0xfffffffffffffffe <= *a8 { // branch-flip
      if *a7 != 0x1 { // branch-flip
        v8._0_16_ = ZEXT816(1) << 0x40;
        v65 = core::ptr::null_mut__;
        v15 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(v8,a2[4] + 0x10,a2[5]);
        if v15 != 0 {
          /* kuna: unstructured goto to label_102f2e948 */ panic!("kuna: unstructured goto to label_102f2e948");
        }
        v9._0_16_ = v8._0_16_;
        v61 = v65;
      }
      else {
        v9._0_16_ = ZEXT816(1) << 0x40;
        v61 = core::ptr::null_mut__;
      }
      __RNvNtCs3D23YHuNlAj_7deltadb6client14safe_path_slug(v8,a5,a6);
      v17 = v8._8_8_ as u64;
      v15 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(v9,v8._8_8_,v65);
      if v15 != 0 {
        v10 = v15;
        v15 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e6a4b0,0x24,&mut v10,0x10967f9b0,0x10967f850);
// label_102f2e948:
        v9._0_8_ = v15;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_namespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x28,v9,0x10967f9b0,0x10967f938);
// label_102f2e970:
        v22 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_mount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x28,0x10967f8d8);
        v8._0_8_ = v22; // return-dupe
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_bumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x2b,v8,0x10967f9b0,0x10967f8f0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if 1 <= v8._0_8_ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v8._0_8_,1);
      }
      v7._0_16_ = v9._0_16_;
      v28 = v61;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,v7);
      v15 = v8._0_8_;
      v17 = v8._8_8_ as u64;
      v22 = a1[3];
      if v22 != 0 { // branch-flip
        v1 = v65;
        v27 = 2;
        v23 = v7._8_8_ as *mut ();
        v24 = v28;
        loop {
          v19 = *a1 as *mut i64;
          v20 = &mut v19[1];
          v25 = *v19;
          v18 = CONCAT17(-(0 <= v25),CONCAT16(-(b'\0' <= (((v25 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v25 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v25 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v25 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v25 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v25 as u64) >> 8) as u8)),-(b'\0' <= (v25 as u8))))))))) & 0x8080808080808080;
          loop {
            while v18 == 0 {
              v21 = &mut v20[1];
              v25 = *v20;
              v19 = &mut v19[-0x178];
              v18 = CONCAT17(-(0 <= v25),CONCAT16(-(b'\0' <= (((v25 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v25 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v25 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v25 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v25 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v25 as u64) >> 8) as u8)),-(b'\0' <= (v25 as u8))))))))) & 0x8080808080808080;
              v20 = v21;
            }
            v3 = (v18 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v18 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v4 = ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) as i32;
            if (v19[-v4 as i64 * 0x2f + -0x21] as *mut i64 == v24 && (v16 = v19[-v4 as i64 * 0x2f + -0x22] as *mut (), memcmp(v16,v23,v24 as u64) == 0)) {
              break;
            }
            v18 = v18 - 1 & v18;
            v22 -= 1;
            if v22 == 0 {
              /* kuna: unstructured goto to label_102f2e6e0 */ panic!("kuna: unstructured goto to label_102f2e6e0");
            }
          }
          v12[0] = v27;
          v26 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v17,v1);
          if SUB168(v26,0) == 0 {
            /* kuna: unstructured goto to label_102f2e970 */ panic!("kuna: unstructured goto to label_102f2e970");
          }
          v11 = SUB168(v26,0);
          v62 = SUB168(v26,8);
          __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(&mut v10,v17,v1);
          __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf3pop(&mut v10);
          v8._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
          v8._0_8_ = &mut v11 as i64;
          v65 = v12;
          v66 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v9,0x109351afe,v8);
          v6 = v9._8_8_;
          v22 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v10,v9._8_8_,v61);
          if v22 != 0 {
            v8._0_8_ = v22;
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_bumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x2b,v8,0x10967f9b0,0x10967f8f0);
          }
          if v9._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v9._0_8_,1);
          }
          v8._8_8_ = v29 as *mut *const ();
          v8._0_8_ = v10;
          v65 = v30;
          if v7._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,v7._0_8_,1);
          }
          v7._0_16_ = v8._0_16_;
          v28 = v65;
          v27 += 1;
          v22 = a1[3];
          v23 = v8._8_8_;
          v24 = v65;
          if !(v22 != 0) {
            break;
          }
        }
// label_102f2e6e0:
      }
      else {
      }
    }
    else {
      __RNvCs22YO9kUvf1T_14worktree_mount27managed_mount_relative_path(v7,a8[1],a8[2],a5,a6);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,v7);
      v15 = v8._0_8_;
      v17 = v8._8_8_ as u64;
    }
    v31 = v7._0_8_;
    v32 = v7._8_8_;
    v58 = a3[0xe];
    v37 = *v5;
    v38 = v5[1];
    v39 = v5[2];
    v52 = a3[8];
    v53 = a3[9];
    v54 = a3[10];
    v55 = a3[0xb];
    v56 = a3[0xc];
    v57 = a3[0xd];
    v44 = *a3;
    v45 = a3[1];
    v46 = a3[2];
    v47 = a3[3];
    v48 = a3[4];
    v49 = a3[5];
    v50 = a3[6];
    v51 = a3[7];
    v43 = a8[2];
    v41 = *a8;
    v42 = a8[1];
    v33 = v28;
    v34 = 0;
    v35 = 1;
    v36 = 0;
    v59 = *a4;
    v60 = a4[1];
    v10 = 0;
    v40 = 0xffffffffffffffff;
    v11 = *a2;
    v62 = a2[1];
    v63._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
    v64._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
    __RNvXsF_Cs22YO9kUvf1T_14worktree_mountNtB5_19WorktreeMountRecordNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,&mut v10);
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBP_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBP_(v9,a1,&mut v11,v8);
    if v9._0_8_ != 2 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount19WorktreeMountRecordEBD_(v9);
    }
    memcpy(a0,&mut v10,0x148);
    if v15 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v15,1);
    return;
  }
  v1 = (v15 + 0xc0) as *mut i64;
  v2 = *((v15 + 200) as *mut u8);
  if v2 != 2 { // branch-flip
    if ((*((v15 + 0x108) as *mut i64) == a3[9] && *((v15 + 0x100) as *mut i64) == a3[8] && (*v1 == *a3)) && (v2 == *(&mut a3[1] as *mut u8))) {
      if v2 & 1 != 0 { // branch-flip
        v14 = *((v15 + 0xc9) as *mut i64) == *((a3 as i64 + 9) as *mut i64) && *((v15 + 0xd1) as *mut i64) == *((a3 as i64 + 0x11) as *mut i64);
      }
      else {
        v14 = 0;
        if *((v15 + 0xc9) as *mut i64) == *((a3 as i64 + 9) as *mut i64) && *((v15 + 0xd1) as *mut i64) == *((a3 as i64 + 0x11) as *mut i64) {
          v14 = *((v15 + 0xd9) as *mut i32) == *((a3 as i64 + 0x19) as *mut i32);
        }
      }
      if (v14 && (*((v15 + 0x140) as *mut i64) == a4[1] && *((v15 + 0x138) as *mut i64) == *a4)) {
        v69 = a3[8] as *mut i64;
        v70 = a3[9] as *mut *const ();
        v71 = a3[10] as *mut i64;
        v72 = a3[0xb] as *mut *const ();
        v73 = a3[0xc];
        v74 = a3[0xd];
        v75 = a3[0xe];
        v8._0_8_ = *a3;
        v8._8_8_ = a3[1] as *mut *const ();
        v65 = a3[2] as i64;
        v66 = a3[3] as *mut *const ();
        v67._0_16_ = *(&mut a3[4] as *mut [u8; 16]);
        v68._0_16_ = *(&mut a3[6] as *mut [u8; 16]);
        if 2 <= *((v15 + 0x130) as *mut u64) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v15 + 0x110) as *mut u64),*((v15 + 0x130) as *mut u64) << 5,8);
        }
        (**((*((v15 + 0xe0) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v15 + 0xf8) as *mut u64),*((v15 + 0xe8) as *mut u64),*((v15 + 0xf0) as *mut u64));
        /* kuna: unstructured goto to label_102f2e3f8 */ panic!("kuna: unstructured goto to label_102f2e3f8");
      }
    }
  }
  else if *((v15 + 0x140) as *mut i64) == a4[1] && *((v15 + 0x138) as *mut i64) == *a4 {
    v69 = a3[8] as *mut i64;
    v70 = a3[9] as *mut *const ();
    v71 = a3[10] as *mut i64;
    v72 = a3[0xb] as *mut *const ();
    v73 = a3[0xc];
    v74 = a3[0xd];
    v75 = a3[0xe];
    v8._0_8_ = *a3;
    v8._8_8_ = a3[1] as *mut *const ();
    v65 = a3[2] as i64;
    v66 = a3[3] as *mut *const ();
    v67._0_16_ = *(&mut a3[4] as *mut [u8; 16]);
    v68._0_16_ = *(&mut a3[6] as *mut [u8; 16]);
// label_102f2e3f8:
    *((v15 + 0x100) as *mut *mut i64) = v69;
    *((v15 + 0x108) as *mut *mut *const ()) = v70;
    *((v15 + 0x110) as *mut *mut i64) = v71;
    *((v15 + 0x118) as *mut *mut *const ()) = v72;
    *((v15 + 0x120) as *mut i64) = v73;
    *((v15 + 0x128) as *mut i64) = v74;
    *((v15 + 0x130) as *mut i64) = v75;
    *v1 = v8._0_8_;
    *((v15 + 200) as *mut *mut *const ()) = v8._8_8_;
    *((v15 + 0xd0) as *mut *mut i64) = v65;
    *((v15 + 0xd8) as *mut *mut *const ()) = v66;
    *((v15 + 0xe0) as *mut [u8; 16]) = v67._0_16_;
    *((v15 + 0xf0) as *mut [u8; 16]) = v68._0_16_;
    __RNvXsF_Cs22YO9kUvf1T_14worktree_mountNtB5_19WorktreeMountRecordNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,v15);
    v15 = *v5;
    if (v15 != -1 && (v15 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[1],v15,1);
    }
    v18 = *a8;
    if (v18 <= 0xfffffffffffffffd && (v18 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a8[1],v18,1);
    }
    v15 = *(a2[4] as *mut i64);
    *(a2[4] as *mut i64) = v15 + -1;
    LORelease();
    if v15 != 1 {
      return;
    }
    DataMemoryBarrier(2,1); // return-dupe
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a2[4]);
    return;
  }
  v8._0_8_ = v15 + 0x30;
  v65 = (v15 + 0x138) as i64;
  v8._8_8_ = __RNvXs4_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBufNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  v66 = __RNvXs8_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_17LocalRepositoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  v67._8_8_ = __RNvXsR_NtCs8Mbv00yxnRz_4core6optionINtB5_6OptionINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtBP_8worktree8WorktreeEENtNtB7_3fmt5Debug3fmtCs22YO9kUvf1T_14worktree_mount as u64;
  v67._0_8_ = v1 as u64;
  v68._8_8_ = __RNvXs3P_NtCs3D23YHuNlAj_7deltadb7historyNtB6_10WorktreeIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as u64;
  v68._0_8_ = a2 as u64;
  v70 = __RNvXs8_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_17LocalRepositoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  v72 = __RNvXs0_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmtCs22YO9kUvf1T_14worktree_mount;
  v69 = a4;
  v71 = a3;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v13,0x1093a2ea6,v8);
  v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs22YO9kUvf1T_14worktree_mount(v13);
  *a0 = 2;
  a0[1] = v17;
  if 1 <= *v5 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[1],*v5,1);
  }
  if 1 <= (*a8 as i64) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a8[1],*a8,1);
  }
  if 2 <= (a3[0xe] as u64) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3[10],a3[0xe] << 5,8);
  }
  (**((a3[4] + 0x20) as *mut *mut *const ()))(a3[7],a3[5],a3[6]);
  v15 = *(a2[4] as *mut i64);
  *(a2[4] as *mut i64) = v15 + -1;
  LORelease();
  if v15 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a2[4]);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2e9b0; symbol: __RNvCs22YO9kUvf1T_14worktree_mount23initialize_mount_tables
// Demangled: worktree_mount::initialize_mount_tables
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount23initialize_mount_tables(mut a0: u64) -> i64
{
  let mut v1: i64; // tmp
  let mut v2: i32; // stack - 0x4c | w22
  let mut v3: *mut *const (); // stack - 0x48 | x19
  let mut v4: i64; // stack - 0x50 | w22 | w8 | x0 | x21 | x8
  let mut v5: u32; // stack - 0x4c | stack - 0x54 | w8
  let mut v6: i64; // x0
  let mut v7: u64; // x22
  let mut v8: *mut *const (); // stack - 0x48 | x19
  let mut v9: u64; // stack - 0x40
  let mut v10: *mut *const (); // stack - 0x38
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&mut v4,a0);
  v3 = v8;
  v1 = v4 as i64;
  if v4 != core::ptr::null_mut__ {
    v7 = *((v8 as i64 + 0x38) as *mut u64);
    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v4,v4,v7,_worktree_mount_schema_version_deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x1d);
    if v4 as i32 != 1 {
      v5 = v4._4_4_;
      if 4 <= v4._4_4_ { // branch-flip
        v4 = &mut v5;
        v8 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        v9 = 0x107e6aaa4;
        v10 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        v6 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a2f0b,&mut v4);
      }
      else {
        v6 = __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12ensure_table(v1,v3);
        if v6 == 0 {
          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v4,v1,v7,_worktree_mount_schema_version_deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x1d);
          if v4 as i32 == 1 {
            return v8 as i64;
          }
          v2 = v4._4_4_;
          v6 = __RNvCs22YO9kUvf1T_14worktree_mount19ensure_mount_tables(v1,v3);
          if v6 == 0 {
            if v2 != 0 {
              return 0;
            }
            v6 = __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import6import(a0);
            if v6 == 0 {
              __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&mut v4,a0);
              if v4 != core::ptr::null_mut__ {
                return __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta13write_version(v4,v8,_worktree_mount_schema_version_deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x1d,3); // tail-call
              }
              return v8 as i64;
            }
          }
        }
      }
      return v6;
    }
  }
  return v8 as i64;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2eb44; symbol: __RNvCs22YO9kUvf1T_14worktree_mount24bound_worktree_histories
// Demangled: worktree_mount::bound_worktree_histories
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount24bound_worktree_histories(mut a0: *mut u64) // return-dupe x3
{
  let mut v1: u64; // tmp
  let mut v2: i64; // stack - 0x80 | x20
  let mut v3: *mut i64; // stack - 0xa0 | x22 | x25 | x26
  let mut v4: u64; // stack - 0x98 | x23 | x8
  let mut v5: i64; // stack - 0x88 | x24
  let mut v6: *mut i64; // stack - 0x90 | x25
  let mut v7: *mut i64; // x25
  let mut v8: *mut i64; // stack - 0xa0 | x22 | x25 | x26
  let mut v9: u64; // x27
  let mut v10: i64; // d0
  let mut v11: i64; // d0 | x1
  let mut v12: u64; // stack - 0x98 | x23 | x9
  let mut v13: *mut i64; // stack - 0x90 | x25
  let mut v14: i64; // stack - 0x88 | x24 | x8
  let mut v15: i64; // stack - 0x80 | stack - 0x88 | x20 | x24
  let mut v16: i64; // stack - 0x78 | x21
  
  __RNvCs22YO9kUvf1T_14worktree_mount10load_state(&mut v3);
  v4 = v12;
  if v3 == core::ptr::null_mut__ {
    *a0 = 0xffffffffffffffff;
    a0[1] = v12;
    return;
  }
  v2 = v15;
  v5 = v14;
  v11 = v12 + 1;
  v6 = &mut v3[1];
  v10 = *v3;
  v12 = CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080;
  v15 = v14;
  v13 = v6;
  v14 = v3 as i64 + v11;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs22YO9kUvf1T_14worktree_mount20BoundWorktreeHistoryEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterNtB13_14MountRecordKeyNtB13_19WorktreeMountRecordENCNvB13_24bound_worktree_histories0EE9from_iterB13_(a0,&mut v3);
  if v4 != 0 {
    if v5 != 0 {
      v11 = *v3;
      v9 = CONCAT17(-(0 <= v11),CONCAT16(-(b'\0' <= (((v11 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v11 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v11 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v11 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v11 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v11 as u64) >> 8) as u8)),-(b'\0' <= (v11 as u8))))))))) & 0x8080808080808080;
      v8 = v3;
      loop {
        while v9 == 0 {
          v7 = &mut v6[1];
          v11 = *v6;
          v8 = &mut v8[-0x178];
          v9 = CONCAT17(-(0 <= v11),CONCAT16(-(b'\0' <= (((v11 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v11 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v11 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v11 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v11 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v11 as u64) >> 8) as u8)),-(b'\0' <= (v11 as u8))))))))) & 0x8080808080808080;
          v6 = v7;
        }
        v1 = (v9 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v9 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v9 = v9 - 1 & v9;
        v5 -= 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&mut v8[-(((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) as i32) as i64 * 0x2f + -0x2f]);
        if !(v5 != 0) {
          break;
        }
      }
    }
    v11 = v4 * 0x179 + 0x181;
    if v11 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v3[v4 * -0x2f + -0x2f],v11,8);
    }
  }
  if v16 == 0 {
    return;
  }
  v4 = v16 * 0x11 & 0xfffffffffffffff8;
  v11 = v4 + v16 + 0x21;
  if v11 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((v2 - v4) + -0x18,v11,8);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2ec98; symbol: __RNvCs22YO9kUvf1T_14worktree_mount24storage_roots_for_source
// Demangled: worktree_mount::storage_roots_for_source
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount24storage_roots_for_source(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: *mut u8, mut a4: u64, mut a5: u64, mut a6: u32)
{
  let mut v1: [u8; 16]; // q1 | stack - 0x58 | x1:x0
  let mut v2: u64; // stack - 0x98 | x20
  let mut v3: *mut u8; // stack - 0x88 | x1 | x20 | x8
  let mut v4: *mut u8; // d0 | stack - 0x70 | stack - 0x78 | x21 | x22 | x8
  let mut v5: [u8; 16]; // q0 | stack - 0x98 | stack - 0xa0 | x0 | x20 | x21
  let mut v6: *mut u8; // stack - 0xb8 | x21
  let mut v7: u64; // q1 | stack - 0x58
  let mut v8: *mut (); // x0
  let mut v9: *mut (); // stack - 0x68 | stack - 0x80 | stack - 0xb0 | x0 | x20 | x21
  let mut v10: u64; // x0
  let mut v11: *mut u8; // stack - 0x70 | stack - 0x88 | stack - 0xb8 | x1 | x20 | x21
  let mut v12: *mut u8; // stack - 0x60 | stack - 0x78 | stack - 0xa8 | x22
  let mut v13: u64; // stack - 0xa0 | x21 | x23
  let mut v14: *mut (); // stack - 0xb0 | x20
  let mut v15: *mut u8; // stack - 0xa8 | x22
  let mut v16: *mut u8; // stack - 0x78 | stack - 0x90 | x8
  let mut v17: *mut (); // stack - 0x80 | x0 | x21 | x22
  let mut v18: *mut u8; // stack - 0x68 | stack - 0x78 | x1 | x22
  let mut v19: *mut (); // q0 | stack - 0x68 | x0 | x20 | x22
  let mut v20: *mut u8; // d1 | stack - 0x60 | stack - 0x78 | x22
  let mut v21: [u8; 16]; // q0 | stack - 0x50
  
  if a6 & 1 != 0 { // branch-flip
    if *a3 & 1 != 0 {
      __RNvCs1aoB3gXmycE_4dirs8home_dir(&mut v3);
      v11 = v3;
      if v3 == 0xffffffffffffffff as *mut u8 {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v4);
        v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs22YO9kUvf1T_14worktree_mount(_failed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x2d,&mut v4);
        *a0 = 0xffffffffffffffff;
        a0[1] = v10;
        return;
      }
      v12 = v18;
      v9 = v17;
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v4,v17,v18);
      if v4 == core::ptr::null_mut__ {
        if v11 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v11,1);
        }
        v3 = _the_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________;
        v17 = 0x2a as *mut ();
        v18 = v19;
        v4 = 0xffffffffffffffff as *mut u8;
        v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs22YO9kUvf1T_14worktree_mount(&mut v3,&mut v4);
        *a0 = 0xffffffffffffffff;
        a0[1] = v10;
        return;
      }
      if 0 <= (v12 as i64) {
        if v12 != core::ptr::null_mut__ { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v13 = 1;
          v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1) as *mut ();
          if v8 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_102f2ecf8 */ panic!("kuna: unstructured goto to label_102f2ecf8");
          }
          v4 = v12;
          v19 = v8;
          memcpy(v8,v9,v12 as u64);
          v20 = v12;
        }
        else {
          v4 = core::ptr::null_mut__;
          v19 = 0x1 as *mut ();
          v20 = core::ptr::null_mut__;
        }
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v3,v9,v12,__deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,6);
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v7,v17,v18,_clonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,6);
        v1._8_8_ = v7;
        v1._0_8_ = v20 as u64;
        *a0 = v4 as u64;
        a0[1] = v19 as u64;
        *(&mut a0[2] as *mut [u8; 16]) = v1._0_16_;
        *(&mut a0[4] as *mut [u8; 16]) = v21._0_16_;
        *(&mut a0[6] as *mut u8) = 1;
        if v3 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v3,1);
        }
        if v11 == core::ptr::null_mut__ {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v11,1); // return-dupe
        return;
      }
      v13 = 0;
// label_102f2ecf8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v13,v12);
      /* kuna: unstructured goto to label_102f2ed04 */ panic!("kuna: unstructured goto to label_102f2ed04");
    }
    __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client27managed_git_repository_root(&mut v4);
    v9 = v19;
    if v4 == 0xffffffffffffffff as *mut u8 {
      /* kuna: unstructured goto to label_102f2ee08 */ panic!("kuna: unstructured goto to label_102f2ee08");
    }
    v11 = v4;
    v12 = v20;
  }
  else {
// label_102f2ed04:
    v1._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name(a4,a5);
    if ((SUB168(v1._0_16_,0) != core::ptr::null_mut__ && (SUB168(v1._0_16_,8) == 4)) && (*SUB168(v1._0_16_,0) == 0x7469672e)) {
      v1._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath6parent(a4,a5);
      if (SUB168(v1._0_16_,0) != 0 && (__RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(&mut v3,SUB168(v1._0_16_,0),SUB168(v1._0_16_,8)), v3 != 0xffffffffffffffff as *mut u8)) {
        v5._8_8_ = v17 as u64;
        v5._0_8_ = v3 as u64;
        v16 = v18;
      }
      else {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v4);
        v5._8_8_ = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs22YO9kUvf1T_14worktree_mount(_git_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x27,&mut v4);
        v5._0_8_ = 0xffffffffffffffff;
      }
    }
    else {
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(v5,a4,a5);
    }
    v13 = v5._0_8_;
    v2 = v5._8_8_;
    v9 = v5._8_8_ as *mut ();
    if v5._0_8_ == -1 {
// label_102f2ee08:
      *a0 = 0xffffffffffffffff;
      a0[1] = v9 as u64;
      return;
    }
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v6,v5._8_8_,v16,__deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,6);
    if v13 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v13,1);
    }
    v9 = v14;
    v11 = v6;
    v12 = v15;
  }
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v4,v9,v12,_worktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,9);
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v7,v9,v12,_clonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,6);
  *a0 = v4 as u64;
  a0[1] = v19 as u64;
  a0[2] = v20 as u64;
  a0[3] = v7;
  *(&mut a0[4] as *mut [u8; 16]) = v21._0_16_;
  *(&mut a0[6] as *mut u8) = 0;
  if v11 == core::ptr::null_mut__ {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v11,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2eff0; symbol: __RNvCs22YO9kUvf1T_14worktree_mount25write_checkout_preference
// Demangled: worktree_mount::write_checkout_preference
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount25write_checkout_preference(mut a0: u64, mut a1: *mut (), mut a2: *mut u64, mut a3: u32) -> u64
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
    v5 = a2[1];
    *v3 = *a2;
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

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2f114; symbol: __RNvCs22YO9kUvf1T_14worktree_mount27managed_mount_relative_path
// Demangled: worktree_mount::managed_mount_relative_path
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount27managed_mount_relative_path(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64)
{
  let mut v1: u64; // d0 | stack - 0x68
  let mut v2: i64; // stack - 0x50 | x0 | x1
  let mut v3: i64; // stack - 0x38 | x0
  let mut v4: i64; // stack - 0x50 | x0
  let mut v5: [u8; 16]; // x1:x0
  let mut v6: u64; // q0 | stack - 0x60
  let mut v7: u64; // stack - 0x58 | x8
  let mut v8: u64; // stack - 0x48 | x20
  let mut v9: u64; // stack - 0x40 | x2
  
  v1 = 0;
  v6 = 1;
  v7 = 0;
  v5 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name();
  if SUB168(v5,0) != 0 { // branch-flip
    v4 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v1,SUB168(v5,0),SUB168(v5,8));
    if v4 == 0 {
      __RNvNtCs3D23YHuNlAj_7deltadb6client14safe_path_slug(&mut v2,a3,a4);
      v3 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v1,v8,v9);
      if v3 == 0 {
        if 1 <= v2 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v2,1);
        }
        *a0 = v1;
        a0[1] = v6;
        a0[2] = v7;
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e6a4b0,0x24,&mut v3,0x10967f9b0,0x10967f850); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    v4 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_allocation_directory_has_a_nameallocation_name_is_a_valid_path_componentmount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x1f,0x10967f8a8);
  }
  v2 = v4;
  v3 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_allocation_name_is_a_valid_path_componentmount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x29,&mut v2,0x10967f9b0,0x10967f8c0);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e6a4b0,0x24,&mut v3,0x10967f9b0,0x10967f850);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2f228; symbol: __RNvCs22YO9kUvf1T_14worktree_mount28worktree_root_for_common_dir
// Demangled: worktree_mount::worktree_root_for_common_dir
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount28worktree_root_for_common_dir(mut a0: u64, mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 16]; // x1:x0
  
  v1 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name();
  if (((SUB168(v1,0) != core::ptr::null_mut__ && (SUB168(v1,8) == 4)) && (*SUB168(v1,0) == 0x7469672e)) && (v1 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath6parent(a1,a2), SUB168(v1,0) != 0)) {
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(a0,SUB168(v1,0),SUB168(v1,8)); // tail-call
    return;
  }
  __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(a0,a1,a2); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2f2a8; symbol: __RNvCs22YO9kUvf1T_14worktree_mount7pin_ref
// Demangled: worktree_mount::pin_ref
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount7pin_ref(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64) // return-dupe
{
  let mut v1: i64; // stack - 0x90 | x1
  let mut v2: *mut u8; // sp | stack - 0x60 | x8
  let mut v3: i64; // stack - 0x78 | x1
  let mut v4: *mut i64; // stack - 0x50 | x22
  let mut v5: *mut u64; // x23
  let mut v6: u64; // stack - 0x88
  let mut v7: u64; // stack - 0x70
  let mut v8: *mut *const (); // stack - 0x58 | x21
  let mut v9: *mut i64; // stack - 0x50 | x22 | x8
  let mut v10: *mut *const (); // stack - 0x48
  
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapNtNtCsbDOmPPY3Dh7_4path8rel_path17RelPathComponentsNvCs22YO9kUvf1T_14worktree_mount20escape_ref_componentEE9from_iterB3w_(&mut v2);
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs22YO9kUvf1T_14worktree_mount(&mut v3,v8,v9,0x107e6a6f2,1);
  if v9 != core::ptr::null_mut__ {
    v5 = (v8 as i64 + 8) as *mut u64;
    v4 = v9;
    loop {
      if v5[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v5,v5[-1],1);
      }
      v5 = &mut v5[3];
      v4 = (v4 as i64 + -1) as i64;
      if !(v4 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v2 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v2 as i64 * 0x18,8);
  }
  v2 = 0x10967f868 as *mut i64;
  v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
  v9 = &mut v3;
  v10 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v1,0x1093a2ea1,&mut v2);
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
  }
  v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v10 = __RNvXsq_NtCs3D23YHuNlAj_7deltadb3gitNtB5_9CommitOidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v2 = &mut v1;
  v9 = a3 as *mut i64;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x109358348,&mut v2);
  if v1 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v1,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2f3dc; symbol: __RNvMCs22YO9kUvf1T_14worktree_mountNtB2_14MountNamespace13relative_path
// Demangled: <worktree_mount::MountNamespace>::relative_path
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCs22YO9kUvf1T_14worktree_mountNtB2_14MountNamespace13relative_path(mut a0: *mut u64, mut a1: *mut i64)
{
  let mut v1: u64; // d0 | stack - 0x40
  let mut v2: i64; // stack - 0x28 | x0
  let mut v3: u64; // q0 | stack - 0x38
  let mut v4: u64; // stack - 0x30 | x8
  
  v1 = 0;
  v3 = 1;
  v4 = 0;
  v2 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v1,*a1 + 0x10,a1[1]);
  if v2 == 0 {
    *a0 = v1;
    a0[1] = v3;
    a0[2] = v4;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_namespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x28,&mut v2,0x10967f9b0,0x10967f938); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2f458; symbol: __RNvMs2_Cs22YO9kUvf1T_14worktree_mountNtB5_16MountLedgerState17checkout_bindings
// Demangled: <worktree_mount::MountLedgerState>::checkout_bindings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_Cs22YO9kUvf1T_14worktree_mountNtB5_16MountLedgerState17checkout_bindings(mut a0: *mut i64, mut a1: *mut i64, mut a2: i64, mut a3: i64)
{
  let mut v1: *mut i64; // x9
  let mut v2: i64; // x10
  let mut v3: i64; // d0 | x9
  
  v1 = *a1 as *mut i64;
  v2 = a1[1];
  *a0 = v1 as i64;
  v3 = *v1;
  a0[1] = CONCAT17(-(0 <= v3),CONCAT16(-(b'\0' <= (((v3 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v3 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v3 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v3 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v3 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v3 as u64) >> 8) as u8)),-(b'\0' <= (v3 as u8))))))))) & 0x8080808080808080;
  a0[2] = &mut v1[1] as i64;
  v3 = a1[3];
  a0[3] = v1 as i64 + v2 + 1;
  a0[4] = v3;
  a0[5] = a2;
  a0[6] = a3;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2f48c; symbol: __RNvMs2_Cs22YO9kUvf1T_14worktree_mountNtB5_16MountLedgerState32checkout_bound_to_other_worktree
// Demangled: <worktree_mount::MountLedgerState>::checkout_bound_to_other_worktree
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_Cs22YO9kUvf1T_14worktree_mountNtB5_16MountLedgerState32checkout_bound_to_other_worktree(mut a0: *mut i64, mut a1: u64, mut a2: u64, mut a3: *mut i64, mut a4: *mut i64) -> u64 // return-dupe
{
  let mut v1: u8; // stack - 0x1ec | w8 | w9
  let mut v2: u8; // w8
  let mut v3: u64; // stack - 0x1c8 | x23
  let mut v4: i32; // tmp
  let mut v5: [u8; 16]; // d0 | q0 | stack - 0x177 | stack - 0x17f | stack - 0x98 | stack - 0xa0 | stack - 0xff
  let mut v6: [u8; 15]; // d1 | stack - 0x167 | stack - 0x16f | stack - 0x88 | stack - 0x90 | stack - 0xef
  let mut v7: *mut (); // stack - 0x1d0 | x24
  let mut v8: u64; // stack - 0x188 | x20
  let mut v9: *mut (); // stack - 0x1d0 | x24
  let mut v10: *mut (); // stack - 0x190 | x9
  let mut v11: *mut (); // stack - 0x150 | stack - 0x1d0 | x24
  let mut v12: *mut (); // stack - 0x110 | stack - 0x190 | x9
  let mut v13: i64; // stack - 0x1e8 | x8 | x9
  let mut v14: i64; // stack - 0x200 | x10 | x8
  let mut v15: i64; // stack - 0x208 | x8
  let mut v16: *mut i64; // x22 | x8
  let mut v17: *mut i64; // x22
  let mut v18: i64; // x25
  let mut v19: u64; // x28
  let mut v20: i64; // d0
  let mut v21: u64; // stack - 0x1c8 | x23
  let mut v22: u8; // stack - 0x1c0 | w8
  let mut v23: u64; // d0 | stack - 0x1bf
  let mut v24: u64; // q0 | stack - 0x1b7
  let mut v25: u64; // d1 | stack - 0x1af
  let mut v26: [u8; 7]; // stack - 0x1a7
  let mut v27: u8; // stack - 0x1a0
  let mut v28: [u8; 7]; // stack - 0x19f
  let mut v29: u16; // stack - 0x198 | w10 | w8
  let mut v30: u8; // stack - 0x196 | w9
  let mut v31: u64; // stack - 0x188 | x20
  let mut v32: u8; // stack - 0x180 | w8
  let mut v33: u64; // d0 | stack - 0x17f
  let mut v34: u64; // q0 | stack - 0x177
  let mut v35: u64; // d1 | stack - 0x16f
  let mut v36: [u8; 7]; // stack - 0x167
  let mut v37: u8; // stack - 0x160
  let mut v38: [u8; 7]; // stack - 0x15f
  let mut v39: u16; // stack - 0x158 | w11 | w8 | w9
  let mut v40: u8; // stack - 0x156 | w10
  let mut v41: u64; // stack - 0x148 | stack - 0x1c8 | x23
  let mut v42: u8; // stack - 0x140 | stack - 0x1c0 | w8
  let mut v43: u64; // d0 | stack - 0x13f | stack - 0x1bf | stack - 0xd0
  let mut v44: u64; // q0 | stack - 0x137 | stack - 0x1b7 | stack - 0xc8
  let mut v45: u64; // d1 | stack - 0x12f | stack - 0x1af | stack - 0xc0
  let mut v46: [u8; 7]; // stack - 0x127 | stack - 0x1a7 | stack - 0xb8
  let mut v47: u8; // stack - 0x120 | stack - 0x1a0 | stack - 0xb1
  let mut v48: [u8; 7]; // stack - 0x11f | stack - 0x19f | stack - 0xb0
  let mut v49: u16; // stack - 0x118 | stack - 0x198 | w10
  let mut v50: u8; // stack - 0x116 | stack - 0x196 | w9
  let mut v51: u64; // stack - 0x108 | stack - 0x188 | x20
  let mut v52: u8; // stack - 0x100 | stack - 0x180 | w8
  let mut v53: u8; // stack - 0x160 | stack - 0x81 | stack - 0xe0
  let mut v54: [u8; 7]; // stack - 0x15f | stack - 0x80 | stack - 0xdf
  let mut v55: u16; // stack - 0x158 | stack - 0xd8 | w11
  let mut v56: u8; // stack - 0x156 | stack - 0xd6 | w10
  let mut v57: u64; // d0 | stack - 0x1bf | stack - 0xd0
  let mut v58: u64; // q0 | stack - 0x1b7 | stack - 0xc8
  let mut v59: u64; // d1 | stack - 0x1af | stack - 0xc0
  let mut v60: [u8; 7]; // stack - 0x1a7 | stack - 0xb8
  let mut v61: u8; // stack - 0x1a0 | stack - 0xb1
  let mut v62: [u8; 7]; // stack - 0x19f | stack - 0xb0
  let mut v63: u64; // d0 | stack - 0x17f | stack - 0xa0
  let mut v64: u64; // q0 | stack - 0x177 | stack - 0x98
  let mut v65: u64; // d1 | stack - 0x16f | stack - 0x90
  let mut v66: [u8; 7]; // stack - 0x167 | stack - 0x88
  let mut v67: u8; // stack - 0x160 | stack - 0x81
  let mut v68: [u8; 7]; // stack - 0x15f | stack - 0x80
  
  v18 = a0[3];
  if v18 != 0 {
    v13 = *a3;
    v1 = *(&mut a3[1] as *mut u8);
    v14 = *((a3 as i64 + 0x11) as *mut i64);
    v15 = *((a3 as i64 + 9) as *mut i64);
    a0 = *a0 as *mut i64;
    v17 = &mut a0[1];
    v20 = *a0;
    v19 = CONCAT17(-(0 <= v20),CONCAT16(-(b'\0' <= (((v20 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v20 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v20 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v20 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v20 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v20 as u64) >> 8) as u8)),-(b'\0' <= (v20 as u8))))))))) & 0x8080808080808080;
    loop {
      while v19 == 0 {
        v16 = &mut v17[1];
        v20 = *v17;
        a0 = &mut a0[-0x178];
        v19 = CONCAT17(-(0 <= v20),CONCAT16(-(b'\0' <= (((v20 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v20 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v20 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v20 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v20 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v20 as u64) >> 8) as u8)),-(b'\0' <= (v20 as u8))))))))) & 0x8080808080808080;
        v17 = v16;
      }
      v3 = (v19 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v19 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v4 = ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) as i32;
      if a0[-v4 as i64 * 0x2f + -0x1d] != -1 {
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v9,a0[-v4 as i64 * 0x2f + -0x1c],a0[-v4 as i64 * 0x2f + -0x1b]);
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v10,a1,a2);
        v8 = v31;
        v3 = v21;
        v7 = v9;
        if v21 != v31 { // branch-flip
// label_102f2f5e0:
          if v22 != 0xff {
            v57 = v23;
            v58 = v24;
            v59 = v25;
            v60 = v26;
            v62 = v28;
            v61 = v27;
          }
          v43 = v57;
          v44 = v58;
          v11 = v7;
          v41 = v3;
          v42 = v22;
          v45 = v59;
          v46 = v60;
          v48 = v62;
          v47 = v61;
          v49 = v29;
          v50 = v30;
          if v32 != 0xff {
            v63 = v33;
            v64 = v34;
            v65 = v35;
            v66 = v36;
            v68 = v38;
            v67 = v37;
          }
          v12 = v10;
          v51 = v8;
          v52 = v32;
          v5._8_8_ = v64;
          v5._0_8_ = v63;
          v6._8_7_ = v66;
          v6._0_8_ = v65;
          v54 = v68;
          v53 = v67;
          v55 = v39;
          v56 = v40;
          if __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3rev3RevNtNtCs82bWklYMk3w_3std4path10ComponentsENtNtNtBa_6traits8iterator8Iterator5eq_byB3_NCINvYB3_B1v_2eqB3_E0ECs22YO9kUvf1T_14worktree_mount(&mut v11,&mut v12) == 0 {
            /* kuna: unstructured goto to label_102f2f524 */ panic!("kuna: unstructured goto to label_102f2f524");
          }
        }
        else if (((v29 as u8 != v39 as u8 || (v29._1_1_ != 0x2)) || (v39._1_1_ != 0x2)) || (memcmp(v9,v10,v21) != 0)) {
          /* kuna: unstructured goto to label_102f2f5e0 */ panic!("kuna: unstructured goto to label_102f2f5e0");
        }
        if (a0[-v4 as i64 * 0x2f + -0x2f] != v13 || (*(&mut a0[-v4 as i64 * 0x2f + -0x2e] as *mut u8) != v1)) {
          return 1;
        }
        v16 = (a0 as i64 + -v4 as i64 * 0x178 + -0x16f) as *mut i64;
        if v1 != b'\0' { // branch-flip
          if *((a0 as i64 + -v4 as i64 * 0x178 + -0x167) as *mut i64) != v14 || *v16 != v15 {
            return 1;
          }
        }
        else if (*v16 != *((a3 as i64 + 9) as *mut i64) || *((a0 as i64 + -v4 as i64 * 0x178 + -0x167) as *mut i64) != *((a3 as i64 + 0x11) as *mut i64)) || *((a0 as i64 + -v4 as i64 * 0x178 + -0x15f) as *mut i32) != *((a3 as i64 + 0x19) as *mut i32) {
          return 1;
        }
        v2 = *(&mut a0[-v4 as i64 * 0x2f + -0x10] as *mut u8);
        if v2 != 2 {
          if a0[-v4 as i64 * 0x2f + -8] != a4[9] || a0[-v4 as i64 * 0x2f + -9] != a4[8] {
            return 1;
          }
          if a0[-v4 as i64 * 0x2f + -0x11] != *a4 {
            return 1;
          }
          if v2 != *(&mut a4[1] as *mut u8) {
            return 1;
          }
          if v2 & 1 != 0 { // branch-flip
            if *((a0 as i64 + -v4 as i64 * 0x178 + -0x77) as *mut i64) != *((a4 as i64 + 0x11) as *mut i64) || *((a0 as i64 + -v4 as i64 * 0x178 + -0x7f) as *mut i64) != *((a4 as i64 + 9) as *mut i64) {
              return 1;
            }
          }
          else if (*((a0 as i64 + -v4 as i64 * 0x178 + -0x7f) as *mut i64) != *((a4 as i64 + 9) as *mut i64) || *((a0 as i64 + -v4 as i64 * 0x178 + -0x77) as *mut i64) != *((a4 as i64 + 0x11) as *mut i64)) || *((a0 as i64 + -v4 as i64 * 0x178 + -0x6f) as *mut i32) != *((a4 as i64 + 0x19) as *mut i32) {
            return 1;
          }
        }
      }
// label_102f2f524:
      v19 = v19 - 1 & v19;
      v18 -= 1;
      if !(v18 != 0) {
        break;
      }
    }
  }
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2f798; symbol: __RNvMs4_Cs22YO9kUvf1T_14worktree_mountNtB5_20MountReplicaIdentity3new
// Demangled: <worktree_mount::MountReplicaIdentity>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_Cs22YO9kUvf1T_14worktree_mountNtB5_20MountReplicaIdentity3new(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16])
{
  let mut v1: i64; // x1
  let mut v2: u64; // x8
  let mut v3: i64; // stack - 0x78 | x12
  let mut v4: i64; // x20
  let mut v5: u64; // q0
  let mut v6: u64; // d1
  let mut v7: [u8; 16]; // q1
  let mut v8: u64; // q1
  let mut v9: u64; // d2
  let mut v10: u64; // q2
  let mut v11: i64; // stack - 0x70 | x9
  let mut v12: *mut [u8; 16]; // stack - 0x68 | x13
  let mut v13: *mut i64; // stack - 0x60
  let mut v14: *mut [u8; 16]; // stack - 0x58 | x11
  let mut v15: i64; // d0 | ram 0x1096816d0 | stack - 0x50 | x8
  let mut v16: i64; // q0 | ram 0x1096816d8 | stack - 0x48 | x10
  let mut v17: u64; // d1 | ram 0x1096816e0 | stack - 0x40
  let mut v18: u64; // q1 | ram 0x1096816e8 | stack - 0x38
  let mut v19: u64; // stack - 0x30 | x10
  let mut v20: u64; // stack - 0x28
  
  v4 = *(&mut a1[2][8] as *mut i64);
  if *((v4 + 0x10) as *mut i64) != 0 { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1096816f0);
  }
  else {
    *((v4 + 0x10) as *mut u64) = 0xffffffffffffffff;
    v11 = v4 + 0x18;
    v19 = *((v4 + 0x58) as *mut u64);
    v14 = &mut a1[3];
    v3 = *(*v14 as *mut i64) + 0x10;
    v12 = &mut a1[2];
    v15 = dat_1096816d0;
    v16 = dat_1096816d8;
    v17 = dat_1096816e0;
    v18 = dat_1096816e8;
    v20 = 0;
    v7 = a1[1];
    *a0 = *a1;
    a0[1] = v7;
    v13 = &mut a1[2][8] as *mut i64;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(&mut v3);
    if ((v15 != 0 && (v16 != 0)) && (v1 = v16 * 0x21 + 0x29, v1 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15 + v16 * -0x20 + -0x20,v1,8);
    }
    v2 = *((v4 + 0x10) as *mut i64) + 1;
    *((v4 + 0x10) as *mut u64) = v2;
    if v2 <= 0x7ffffffffffffffe {
      v9 = *((v4 + 0x460) as *mut u64);
      v10 = *((v4 + 0x468) as *mut u64);
      v5 = *((v4 + 0xb0) as *mut u64);
      v6 = *((v4 + 0xb8) as *mut u64);
      v8 = *((v4 + 0xc0) as *mut u64);
      *(a0[2] as *mut u64) = *((v4 + 0xa8) as *mut u64);
      *(&mut a0[2][8] as *mut u64) = v5;
      *(a0[3] as *mut u64) = v6;
      *(&mut a0[3][8] as *mut u64) = v8;
      *(a0[4] as *mut u64) = v9;
      *(&mut a0[4][8] as *mut u64) = v10;
      return;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109681c30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2f890; symbol: __RNvMs5_Cs22YO9kUvf1T_14worktree_mountNtB5_17MountRequestGuard10is_current
// Demangled: <worktree_mount::MountRequestGuard>::is_current
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs5_Cs22YO9kUvf1T_14worktree_mountNtB5_17MountRequestGuard10is_current(mut a0: *mut ()) -> bool
{
  let mut v1: *mut i64; // x23
  let mut v2: i64; // x27
  let mut v3: i64; // stack - 0x88 | x14
  let mut v4: i64; // stack - 0xa0 | x12 | x23
  let mut v5: u64; // stack - 0x98 | x15 | x28
  let mut v6: u64; // x26
  let mut v7: i64; // x28
  let mut v8: u8; // w20
  let mut v9: *mut (); // x0 | x19
  let mut v10: bool; // tmpzr | w0 | zr
  let mut v11: i32; // w0
  let mut v12: u64; // stack - 0x98 | stack - 0xa8 | x1 | x3 | x8
  let mut v13: u8; // b8 | d8 | h8 | s8 | w8
  let mut v14: i64; // x25 | x8
  let mut v15: i64; // stack - 0x90 | x1 | x10
  let mut v16: i64; // stack - 0x80 | x16
  let mut v17: i64; // x21
  let mut v18: u64; // x22
  let mut v19: u64; // x23 | x27
  let mut v20: u64; // x24
  let mut v21: i64; // stack - 0x78 | x10 | x27
  let mut v22: u64; // d9
  
  v9 = a0;
  v17 = *((a0 as i64 + 200) as *mut i64);
  v18 = *((v17 + 0x10) as *mut u64);
  if 0x7fffffffffffffff <= v18 {
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10967fb80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v21 = *((a0 as i64 + 0x1b0) as *mut i64);
  *((v17 + 0x10) as *mut u64) = v18 + 1;
  if *((v17 + 0x30) as *mut i64) != 0 {
    v1 = (a0 as i64 + 0x139) as *mut i64;
    a0 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyEB1R_(v17 + 0x38,a0 as i64 + 0x130) as u64;
    v14 = *((v17 + 0x18) as *mut i64);
    v5 = *((v17 + 0x20) as *mut u64);
    v13 = ((a0 as u64) >> 0x39) as u8;
    v3 = *((v9 as i64 + 0x150) as *mut i64);
    v6 = *((v9 as i64 + 0x158) as *mut u64);
    v16 = *((v9 as i64 + 0x130) as *mut i64);
    v8 = *((v9 as i64 + 0x138) as *mut u8);
    if v8 & 1 != 0 { // branch-flip
      v15 = 0;
      v4 = *v1;
      v7 = *((v9 as i64 + 0x141) as *mut i64);
      v20 = a0 as u64 & v5;
      v22 = *((v14 + v20) as *mut u64);
      v12 = CONCAT17(-(((v22 as u64) >> 0x38) as u8 == v13),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == v13),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == v13),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == v13),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == v13),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == v13),CONCAT11(-(((v22 as u64) >> 8) as u8 == v13),-(v22 as u8 == v13))))))));
      loop {
        v12 &= 0x8080808080808080;
        if v12 != 0 {
          loop {
            v19 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
            v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
            v19 = v20 + ((LZCOUNT(v19 >> 0x20 | v19 << 0x20) as u64) >> 3) & v5;
            v2 = v14 + v19 * -0x90;
            if ((v3 == *((v2 + -0x70) as *mut i64) && v6 == *((v2 + -0x68) as *mut u64) || ((v6 == *((v2 + -0x68) as *mut u64) && (v11 = memcmp((v3 + 0x10) as *mut (),(*((v2 + -0x70) as *mut i64) + 0x10) as *mut (),v6), v11 == 0)))) && ((v16 == *((v2 + -0x90) as *mut i64) && ((*((v2 + -0x88) as *mut u8) == v8 && (v7 == *((v2 + -0x7f) as *mut i64) && v4 == *((v2 + -0x87) as *mut i64))))))) {
              /* kuna: unstructured goto to label_102f2fb2c */ panic!("kuna: unstructured goto to label_102f2fb2c");
            }
            v12 = v12 - 1 & v12;
            if !(v12 != 0) {
              break;
            }
          }
        }
        if NEON_umaxv(CONCAT17(-(((v22 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v22 as u64) >> 8) as u8 == 0xff),-(v22 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v15 += 8;
        v20 = v20 + v15 & v5;
        v22 = *((v14 + v20) as *mut u64);
        v12 = CONCAT17(-(((v22 as u64) >> 0x38) as u8 == v13),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == v13),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == v13),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == v13),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == v13),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == v13),CONCAT11(-(((v22 as u64) >> 8) as u8 == v13),-(v22 as u8 == v13))))))));
      }
    }
    else {
      v15 = 0;
      v20 = a0 as u64 & v5;
      v22 = *((v14 + v20) as *mut u64);
      v12 = CONCAT17(-(((v22 as u64) >> 0x38) as u8 == v13),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == v13),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == v13),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == v13),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == v13),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == v13),CONCAT11(-(((v22 as u64) >> 8) as u8 == v13),-(v22 as u8 == v13))))))));
      loop {
        v12 &= 0x8080808080808080;
        if v12 != 0 {
          loop {
            v19 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
            v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
            v19 = v20 + ((LZCOUNT(v19 >> 0x20 | v19 << 0x20) as u64) >> 3) & v5;
            v4 = v14 + v19 * -0x90;
            if (((v3 == *((v4 + -0x70) as *mut i64) && v6 == *((v4 + -0x68) as *mut u64) || ((v6 == *((v4 + -0x68) as *mut u64) && (v11 = memcmp((v3 + 0x10) as *mut (),(*((v4 + -0x70) as *mut i64) + 0x10) as *mut (),v6), v11 == 0)))) && (v16 == *((v4 + -0x90) as *mut i64))) && ((*((v4 + -0x88) as *mut u8) == v8 && ((*((v9 as i64 + 0x139) as *mut i64) == *((v4 + -0x87) as *mut i64) && *((v9 as i64 + 0x141) as *mut i64) == *((v4 + -0x7f) as *mut i64)) && *((v9 as i64 + 0x149) as *mut i32) == *((v4 + -0x77) as *mut i32))))) {
              /* kuna: unstructured goto to label_102f2fb2c */ panic!("kuna: unstructured goto to label_102f2fb2c");
            }
            v12 = v12 - 1 & v12;
            if !(v12 != 0) {
              break;
            }
          }
        }
        if NEON_umaxv(CONCAT17(-(((v22 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v22 as u64) >> 8) as u8 == 0xff),-(v22 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v15 += 8;
        v20 = v20 + v15 & v5;
        v22 = *((v14 + v20) as *mut u64);
        v12 = CONCAT17(-(((v22 as u64) >> 0x38) as u8 == v13),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == v13),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == v13),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == v13),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == v13),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == v13),CONCAT11(-(((v22 as u64) >> 8) as u8 == v13),-(v22 as u8 == v13))))))));
      }
    }
  }
// label_102f2fbfc:
  v10 = 0;
// label_102f2fc00:
  *((v17 + 0x10) as *mut u64) = v18;
  return v10;
// label_102f2fb2c:
  v14 += v19 * -0x90;
  if (*((v14 + -0x10) as *mut i64) == v21 && ((*((v14 + -0x60) as *mut i64) == *((v9 as i64 + 0x160) as *mut i64) && (*((v14 + -0x58) as *mut u8) == *((v9 as i64 + 0x168) as *mut u8))))) {
    if *((v14 + -0x58) as *mut u8) != b'\0' { // branch-flip
      if *((v14 + -0x4f) as *mut i64) == *((v9 as i64 + 0x171) as *mut i64) && *((v14 + -0x57) as *mut i64) == *((v9 as i64 + 0x169) as *mut i64) {
// label_102f2fbac:
        if ((*((v14 + -0x18) as *mut i64) == *((v9 as i64 + 0x1a8) as *mut i64) && *((v14 + -0x20) as *mut i64) == *((v9 as i64 + 0x1a0) as *mut i64) && (*((v14 + -0x40) as *mut i64) == *((v9 as i64 + 0x180) as *mut i64))) && (*((v14 + -0x38) as *mut u8) == *((v9 as i64 + 0x188) as *mut u8))) {
          if *((v14 + -0x38) as *mut u8) != b'\0' { // branch-flip
            v10 = *((v14 + -0x37) as *mut i64) == *((v9 as i64 + 0x189) as *mut i64) && *((v14 + -0x2f) as *mut i64) == *((v9 as i64 + 0x191) as *mut i64);
          }
          else {
            v10 = 0;
            if *((v14 + -0x37) as *mut i64) == *((v9 as i64 + 0x189) as *mut i64) && *((v14 + -0x2f) as *mut i64) == *((v9 as i64 + 0x191) as *mut i64) {
              v10 = *((v14 + -0x27) as *mut i32) == *((v9 as i64 + 0x199) as *mut i32);
            }
          }
          /* kuna: unstructured goto to label_102f2fc00 */ panic!("kuna: unstructured goto to label_102f2fc00");
        }
      }
    }
    else if (*((v14 + -0x57) as *mut i64) == *((v9 as i64 + 0x169) as *mut i64) && *((v14 + -0x4f) as *mut i64) == *((v9 as i64 + 0x171) as *mut i64)) && *((v14 + -0x47) as *mut i32) == *((v9 as i64 + 0x179) as *mut i32) {
      /* kuna: unstructured goto to label_102f2fbac */ panic!("kuna: unstructured goto to label_102f2fbac");
    }
  }
  /* kuna: unstructured goto to label_102f2fbfc */ panic!("kuna: unstructured goto to label_102f2fbfc");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2fc5c; symbol: __RNvMs9_Cs22YO9kUvf1T_14worktree_mountNtB5_18IdleNamespaceClaim7archive
// Demangled: <worktree_mount::IdleNamespaceClaim>::archive
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs9_Cs22YO9kUvf1T_14worktree_mountNtB5_18IdleNamespaceClaim7archive(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: [u8; 328]; // stack - 0x198
  let mut v2: [u8; 16]; // stack - 0xc70
  let mut v3: *mut i64; // stack - 0xc98 | x23
  let mut v4: [u8; 2752]; // stack - 0xc60
  let mut v5: *mut i64; // stack - 0xc88 | x8
  let mut v6: i64; // tmp_ldxn | x8 | x9
  let mut v7: *mut [u8; 16]; // x0 | x20
  let mut v8: *mut i64; // stack - 0xc98 | x23
  let mut v9: [u8; 16]; // d0 | q0
  let mut v10: u64; // stack - 0xc80 | x9
  let mut v11: u16; // stack - 0xc78 | w8
  let mut v12: *mut [u8; 16]; // stack - 0x1a0 | x0 | x20
  let mut v13: u8; // stack - 0x50
  let mut v14: [u8; 8]; // q0 | stack - 0xc90
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut [u8; 16];
  if v7 != core::ptr::null_mut__ { // branch-flip
    v9._8_8_ = 1;
    v9._0_8_ = 1;
    *v7 = v9._0_16_;
    *(v7[1] as *mut u64) = 0;
    v7[2][0] = 0;
    *(&mut v7[2][8] as *mut u64) = 0;
    v7[3][8] = 0;
    *(v7[4] as *mut u64) = 0;
    v7[5][0] = 0;
    v7[5][8] = 0;
    v6 = *(*v7 as *mut i64);
    *(*v7 as *mut i64) = v6 + 1;
    if 0 <= v6 {
      v11 = *((a1 as i64 + 0x40) as *mut u16);
      v8 = *((a1 as i64 + 0x20) as *mut *mut i64);
      v6 = *v8;
      *v8 = v6 + 1;
      if 0 <= v6 {
        v14._0_16_ = *((a1 as i64 + 0x28) as *mut [u8; 16]);
        v6 = **((a1 as i64 + 0x30) as *mut *mut i64);
        **((a1 as i64 + 0x30) as *mut *mut i64) = v6 + 1;
        if 0 <= v6 {
          v10 = *((a1 as i64 + 0x38) as *mut u64);
          v3 = v8;
          memcpy(v1,a1,0x148);
          v12 = v7;
          v13 = 0;
          __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMs9_Cs22YO9kUvf1T_14worktree_mountNtB1a_18IdleNamespaceClaim7archive0EB1a_(v2,&mut v3,v4,0x10967fa08);
          __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs22YO9kUvf1T_14worktree_mount(v2);
          *a0 = v7 as i64;
          *(&mut a0[2] as *mut u8) = 0;
          v6 = *v8;
          *v8 = v6 + -1;
          LORelease();
          if v6 != 1 { // branch-flip
            v6 = *v5;
            *v5 = v6 + -1;
            LORelease();
          }
          else {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v3);
            v6 = *v5;
            *v5 = v6 + -1;
            LORelease();
          }
          if v6 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v5);
          return;
        }
      }
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
  }
  (*(SoftwareBreakpoint(1,0x102f2fdd4) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f2fdd4; symbol: __RNvMs_Cs22YO9kUvf1T_14worktree_mountNtB4_12StorageRoots11mount_paths
// Demangled: <worktree_mount::StorageRoots>::mount_paths
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_Cs22YO9kUvf1T_14worktree_mountNtB4_12StorageRoots11mount_paths(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: u64, mut a3: u64)
{
  let mut v1: u64; // x22
  let mut v2: [u8; 16]; // q0 | stack - 0x100 | stack - 0xb8 | x1:x0 | x8
  let mut v3: u64; // stack - 0x128 | x20
  let mut v4: u64; // stack - 0x108 | stack - 0x80 | x25 | x26
  let mut v5: u64; // stack - 0x108 | stack - 0x80 | x23 | x24
  let mut v6: i64; // stack - 0x88 | x23
  let mut v7: [u8; 16]; // q0 | stack - 0x110 | stack - 0x130 | x1 | x20
  let mut v8: [u8; 16]; // q0 | q1 | stack - 0x110 | stack - 0xc8 | x1 | x23 | x25
  let mut v9: [u8; 16]; // q1 | stack - 0xc8
  let mut v10: i64; // stack - 0x88 | x0 | x23 | x25
  let mut v11: *mut i64; // stack - 0x70 | x0 | x8
  let mut v12: *mut *mut i64; // d0 | stack - 0xb0 | stack - 0xf8 | x0 | x8
  let mut v13: i64; // stack - 0x98 | x0
  let mut v14: [u8; 16]; // q2 | stack - 0xe0
  let mut v15: i64; // stack - 0x88 | x0 | x25
  let mut v16: *mut *mut i64; // stack - 0xb0 | x0
  let mut v17: *mut i64; // stack - 0x70 | x0
  let mut v18: u64; // x0 | x21
  let mut v19: u64; // stack - 0x100 | stack - 0x120 | x3 | x8
  let mut v20: u64; // stack - 0x100 | stack - 0xb8 | x2 | x8
  let mut v21: *mut *mut i64; // d0 | stack - 0xb0 | stack - 0xf8
  let mut v22: *mut *const (); // d1 | q0 | stack - 0xa8 | stack - 0xf0
  let mut v23: u64; // q1 | stack - 0xa0 | stack - 0xe8 | x8
  let mut v24: u64; // stack - 0xd0 | x8
  let mut v25: u64; // stack - 0x100 | stack - 0xb8 | x8
  let mut v26: *mut *const (); // d1 | q0 | stack - 0xa8 | stack - 0xf0
  let mut v27: u64; // q1 | stack - 0xa0 | stack - 0xe8 | x8
  let mut v28: u64; // stack - 0x90 | x1
  let mut v29: u64; // stack - 0x80 | x24 | x26
  let mut v30: u64; // stack - 0x78
  let mut v31: *mut *const (); // stack - 0x68 | x1
  
  if *((a1 as i64 + 0x30) as *mut u8) != 0x1 { // branch-flip
    __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(v7,a2,a3);
  }
  else {
    v2._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(a2,a3);
    if SUB168(v2._0_16_,0) == 0 {
      /* kuna: unstructured goto to label_102f30038 */ panic!("kuna: unstructured goto to label_102f30038");
    }
    v8._0_16_ = ZEXT816(1) << 0x40;
    v20 = 0;
    v15 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(v8,SUB168(v2._0_16_,0),SUB168(v2._0_16_,8));
    if v15 != 0 {
      v10 = v15;
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_an_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x31,&mut v10,0x10967f9b0,0x10967fa20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v7._0_16_ = v8._0_16_;
    v19 = v20;
  }
  v3 = v7._8_8_;
  __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(v9,*((a1 as i64 + 8) as *mut u64),*((a1 as i64 + 0x10) as *mut u64),v7._8_8_,v19);
  v18 = *((a1 as i64 + 0x20) as *mut u64);
  v1 = *((a1 as i64 + 0x28) as *mut u64);
  v2._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(a2,a3);
  if SUB168(v2._0_16_,0) != core::ptr::null_mut__ { // branch-flip
    v11 = SUB168(v2._0_16_,0);
    v31 = SUB168(v2._0_16_,8);
    v2._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(a2,a3);
    if SUB168(v2._0_16_,0) != 0 { // branch-flip
      __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(&mut v10,SUB168(v2._0_16_,0),SUB168(v2._0_16_,8));
    }
    else {
      v10 = 0;
      v29 = 1;
      v30 = 0;
    }
    v12 = &mut v11;
    v26 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x109439918,&mut v12);
    v4 = v8._8_8_;
    v16 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v10,v8._8_8_,v20) as *mut *mut i64;
    if v16 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102f30070 */ panic!("kuna: unstructured goto to label_102f30070");
    }
    if v8._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v8._0_8_,1);
    }
    v4 = v29;
    v15 = v10;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(&mut v12,v18,v1,v29,v30);
    v2._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(a2,a3);
    if SUB168(v2._0_16_,0) == 0 {
      /* kuna: unstructured goto to label_102f30098 */ panic!("kuna: unstructured goto to label_102f30098");
    }
    v13 = SUB168(v2._0_16_,0);
    v28 = SUB168(v2._0_16_,8);
    v2._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(a2,a3);
    if SUB168(v2._0_16_,0) != 0 { // branch-flip
      __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(&mut v10,SUB168(v2._0_16_,0),SUB168(v2._0_16_,8));
    }
    else {
      v10 = 0;
      v29 = 1;
      v30 = 0;
    }
    v11 = &mut v13;
    v31 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x10934e06a,&mut v11);
    v5 = v8._8_8_;
    v17 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v10,v8._8_8_,v20) as *mut i64;
    if v17 == core::ptr::null_mut__ {
      if v8._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v8._0_8_,1);
      }
      v5 = v29;
      v6 = v10;
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(v14,v18,v1,v29,v30);
      v20 = v25;
      v23 = v27;
      v21 = v12;
      v22 = v26;
      v2._8_8_ = v12 as u64;
      v2._0_8_ = v25;
      *(a0[2] as *mut *mut *const ()) = v26;
      *(&mut a0[2][8] as *mut u64) = v27;
      a0[3] = v14._0_16_;
      v8._0_16_ = v9._0_16_;
      *(a0[4] as *mut u64) = v24;
      *a0 = v9._0_16_;
      a0[1] = v2._0_16_;
      if v6 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v6,1);
      }
      if v15 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v15,1);
      }
      if v7._0_8_ == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v7._0_8_,1);
      return;
    }
  }
  else {
    v16 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_mount_relative_path_should_have_a_final_componentgit_dir_component_should_be_a_valid_relative_pathallocation_directory_has_a_nameallocation_name_is_a_valid_path_componentmount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x31,0x10967f878) as *mut *mut i64;
// label_102f30070:
    v12 = v16;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_git_dir_component_should_be_a_valid_relative_pathallocation_directory_has_a_nameallocation_name_is_a_valid_path_componentmount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x31,&mut v12,0x10967f9b0,0x10967f890);
// label_102f30098:
    v17 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_mount_relative_path_should_have_a_final_componentgit_dir_component_should_be_a_valid_relative_pathallocation_directory_has_a_nameallocation_name_is_a_valid_path_componentmount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x31,0x10967f908) as *mut i64;
  }
  v11 = v17;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_Jujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x3a,&mut v11,0x10967f9b0,0x10967f920);
// label_102f30038:
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v8);
  v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs22YO9kUvf1T_14worktree_mount(_mount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x2a,v8);
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *((*a0 as i64 + 8) as *mut u64) = v18;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30128; symbol: __RNvMs_Cs22YO9kUvf1T_14worktree_mountNtB4_12StorageRoots15namespace_paths
// Demangled: <worktree_mount::StorageRoots>::namespace_paths
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_Cs22YO9kUvf1T_14worktree_mountNtB4_12StorageRoots15namespace_paths(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: *mut i64) // return-dupe x2
{
  let mut v1: u64; // x24
  let mut v2: u64; // x22
  let mut v3: [u8; 16]; // q1 | stack - 0x98 | stack - 0xa0
  let mut v4: [u8; 16]; // q0 | stack - 0x88 | stack - 0x90
  let mut v5: i64; // stack - 0xa0 | x20
  let mut v6: u64; // stack - 0x98 | x21
  let mut v7: u64; // stack - 0x90 | x23
  let mut v8: i64; // stack - 0xa0 | x20
  let mut v9: u64; // stack - 0x88
  let mut v10: u64; // d1 | stack - 0x70
  let mut v11: i64; // stack - 0x58 | x0
  let mut v12: u64; // stack - 0x98 | x21
  let mut v13: u64; // stack - 0x90 | x23
  let mut v14: u64; // d0 | stack - 0x80
  let mut v15: u64; // q0 | stack - 0x78
  let mut v16: u64; // q1 | stack - 0x68
  let mut v17: u64; // stack - 0x60 | x8
  
  if *((a1 as i64 + 0x30) as *mut u8) == 0x1 {
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    return;
  }
  v8 = 0;
  v12 = 1;
  v13 = 0;
  v11 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v8,*a2 + 0x10,a2[1]);
  v5 = v8;
  if v11 == 0 {
    v7 = v13;
    v6 = v12;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(&mut v8,*((a1 as i64 + 8) as *mut u64),*((a1 as i64 + 0x10) as *mut u64),v12,v13);
    v1 = *((a1 as i64 + 0x20) as *mut u64);
    v2 = *((a1 as i64 + 0x28) as *mut u64);
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(&mut v9,v1,v2,v6,v7);
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(&mut v10,v1,v2,v6,v7);
    *(a0[2] as *mut u64) = v14;
    *(&mut a0[2][8] as *mut u64) = v15;
    *(a0[3] as *mut u64) = v10;
    *(&mut a0[3][8] as *mut u64) = v16;
    *(a0[4] as *mut u64) = v17;
    v3._8_8_ = v12;
    v3._0_8_ = v8;
    v4._8_8_ = v9;
    v4._0_8_ = v13;
    *a0 = v3._0_16_;
    a0[1] = v4._0_16_;
    if v5 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5,1);
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_namespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x28,&mut v11,0x10967f9b0,0x10967f938); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30248; symbol: __RNvMsd_Cs22YO9kUvf1T_14worktree_mountNtB5_11MountEvents4send
// Demangled: <worktree_mount::MountEvents>::send
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsd_Cs22YO9kUvf1T_14worktree_mountNtB5_11MountEvents4send(mut a0: *mut i64, mut a1: *mut ()) // return-dupe x3
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut u64; // stack - 0x50 | x21
  let mut v3: *mut i64; // x8
  let mut v4: u64; // x0 | x20
  let mut v5: i64; // tmp_ldxn | x22 | x8
  let mut v6: u8; // stack - 0x48 | w8
  
  v5 = *a0;
  if *((v5 + 0x10) as *mut i64) != 0 { // branch-flip
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
    if dat_109a3e160 & 0x7fffffffffffffff == 0 {
      /* kuna: unstructured goto to label_102f3028c */ panic!("kuna: unstructured goto to label_102f3028c");
    }
// label_102f3045c:
    v4 = __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path();
    if *((v5 + 0x18) as *mut u8) != b'\0' {
      /* kuna: unstructured goto to label_102f304d0 */ panic!("kuna: unstructured goto to label_102f304d0");
    }
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEE6retainNCNvMsd_B1D_NtB1D_11MountEvents4send0EB1D_(v5 + 0x20,a1);
    if v4 as i32 == 0 {
      /* kuna: unstructured goto to label_102f302b0 */ panic!("kuna: unstructured goto to label_102f302b0");
    }
  }
  else {
    __RINvMNtNtNtCs82bWklYMk3w_3std3sys4sync8once_boxINtB3_7OnceBoxNtNtNtNtNtB7_3pal4unix4sync5mutex5MutexE10initializeNCNvMNtNtB5_5mutex7pthreadNtB1S_5Mutex3get0ECs22YO9kUvf1T_14worktree_mount(v5 + 0x10);
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
    if dat_109a3e160 & 0x7fffffffffffffff != 0 {
      /* kuna: unstructured goto to label_102f3045c */ panic!("kuna: unstructured goto to label_102f3045c");
    }
// label_102f3028c:
    if *((v5 + 0x18) as *mut u8) != b'\0' {
      v6 = 0;
      loop {
        v2 = (v5 + 0x10) as *mut u64;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x2b,&mut v2,0x10967f950,0x10967fa38);
// label_102f304d0:
        v6 = v4 as u8 ^ 1;
      }
    }
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEE6retainNCNvMsd_B1D_NtB1D_11MountEvents4send0EB1D_(v5 + 0x20,a1);
  }
  if dat_109a3e160 & 0x7fffffffffffffff != 0 {
    if __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1 == 0 {
      *((v5 + 0x18) as *mut u8) = 1;
    }
  }
// label_102f302b0:
  __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*((v5 + 0x10) as *mut u64));
  v1 = *((a1 as i64 + 8) as *mut u8) - 2;
  if *((a1 as i64 + 8) as *mut u8) <= 1 {
    v1 = 0x1;
  }
  if v1 == b'\0' {
    v3 = *(((a1 as i64 + 0x10) as *mut u64) as *mut *mut i64);
    v5 = *v3;
    *v3 = v5 + -1;
    LORelease();
    if v5 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((a1 as i64 + 0x10) as *mut u64);
    }
    v3 = *(((a1 as i64 + 0x20) as *mut u64) as *mut *mut i64);
    v5 = *v3;
    *v3 = v5 + -1;
    LORelease();
    if v5 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_((a1 as i64 + 0x20) as *mut u64); // tail-call
    return;
  }
  if v1 == 0x1 {
    v3 = *(((a1 as i64 + 0x20) as *mut u64) as *mut *mut i64);
    v5 = *v3;
    *v3 = v5 + -1;
    LORelease();
    if v5 != 1 { // branch-flip
      v5 = **((a1 as i64 + 0x30) as *mut *mut i64);
      **((a1 as i64 + 0x30) as *mut *mut i64) = v5 + -1;
      LORelease();
    }
    else {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((a1 as i64 + 0x20) as *mut u64);
      v5 = **((a1 as i64 + 0x30) as *mut *mut i64);
      **((a1 as i64 + 0x30) as *mut *mut i64) = v5 + -1;
      LORelease();
    }
    if v5 != 1 { // branch-flip
      v5 = **((a1 as i64 + 0x40) as *mut *mut i64);
      **((a1 as i64 + 0x40) as *mut *mut i64) = v5 + -1;
      LORelease();
      if v5 != 1 {
        return;
      }
    }
    else {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(a1 as i64 + 0x30);
      v5 = **((a1 as i64 + 0x40) as *mut *mut i64);
      **((a1 as i64 + 0x40) as *mut *mut i64) = v5 + -1;
      LORelease();
      if v5 != 1 {
        return;
      }
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexNtNtCs3D23YHuNlAj_7deltadb8worktree23SkippedDirectoryNoticesEE9drop_slowB2c_(a1 as i64 + 0x40); // tail-call
    return;
  }
  v3 = *(((a1 as i64 + 0x28) as *mut u64) as *mut *mut i64);
  v5 = *v3;
  *v3 = v5 + -1;
  LORelease();
  if v5 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((a1 as i64 + 0x28) as *mut u64);
  }
  if *((a1 as i64 + 0x10) as *mut i64) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a1 as i64 + 0x18) as *mut u64),*((a1 as i64 + 0x10) as *mut i64),1);
  }
  v3 = *(((a1 as i64 + 0x38) as *mut u64) as *mut *mut i64);
  v5 = *v3;
  *v3 = v5 + -1;
  LORelease();
  if v5 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorE9drop_slowCsknDSj2gI8Pz_4gpui((a1 as i64 + 0x38) as *mut u64); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f304d8; symbol: __RNvMsd_Cs22YO9kUvf1T_14worktree_mountNtB5_11MountEvents9subscribe
// Demangled: <worktree_mount::MountEvents>::subscribe
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsd_Cs22YO9kUvf1T_14worktree_mountNtB5_11MountEvents9subscribe(mut a0: *mut ()) -> u64
{
  let mut v1: u8; // w24
  let mut v2: *mut u64; // stack - 0x60 | x22
  let mut v3: u32; // w24
  let mut v4: i64; // x25
  let mut v5: [u8; 16]; // x1:x0
  let mut v6: u8; // stack - 0x58 | w24
  
  v5 = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEBQ_();
  if *((a0 as i64 + 0x10) as *mut i64) != 0 { // branch-flip
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
    if dat_109a3e160 & 0x7fffffffffffffff == 0 {
      /* kuna: unstructured goto to label_102f30528 */ panic!("kuna: unstructured goto to label_102f30528");
    }
// label_102f305bc:
    v3 = __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() ^ 1;
    v1 = v3 as u8;
    if *((a0 as i64 + 0x18) as *mut u8) != b'\0' {
      /* kuna: unstructured goto to label_102f305cc */ panic!("kuna: unstructured goto to label_102f305cc");
    }
// label_102f30534:
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEE6retainNCNvMsd_B1D_NtB1D_11MountEvents9subscribe0EB1D_(a0 as i64 + 0x20);
    v4 = *((a0 as i64 + 0x30) as *mut i64);
    if v4 == *((a0 as i64 + 0x20) as *mut i64) {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEE8grow_oneB1K_(a0 as i64 + 0x20);
    }
    *((*((a0 as i64 + 0x28) as *mut i64) + v4 * 8) as *mut i64) = SUB168(v5,0);
    *((a0 as i64 + 0x30) as *mut i64) = v4 + 1;
    if (v3 & 1 != 0 || (dat_109a3e160 & 0x7fffffffffffffff == 0)) {
      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*((a0 as i64 + 0x10) as *mut u64)); // return-dupe
      return SUB168(v5,8);
    }
  }
  else {
    __RINvMNtNtNtCs82bWklYMk3w_3std3sys4sync8once_boxINtB3_7OnceBoxNtNtNtNtNtB7_3pal4unix4sync5mutex5MutexE10initializeNCNvMNtNtB5_5mutex7pthreadNtB1S_5Mutex3get0ECs22YO9kUvf1T_14worktree_mount(a0 as i64 + 0x10);
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
    if dat_109a3e160 & 0x7fffffffffffffff != 0 {
      /* kuna: unstructured goto to label_102f305bc */ panic!("kuna: unstructured goto to label_102f305bc");
    }
// label_102f30528:
    v3 = 0;
    v1 = 0;
    if *((a0 as i64 + 0x18) as *mut u8) == b'\0' {
      /* kuna: unstructured goto to label_102f30534 */ panic!("kuna: unstructured goto to label_102f30534");
    }
// label_102f305cc:
    v6 = v1;
    v2 = (a0 as i64 + 0x10) as *mut u64;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x2b,&mut v2,0x10967f950,0x10967fa50);
  }
  if __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1 == 0 {
    *((a0 as i64 + 0x18) as *mut u8) = 1;
  }
  __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*((a0 as i64 + 0x10) as *mut u64));
  return SUB168(v5,8);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f3060c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore11inspections
// Demangled: <worktree_mount::WorktreeMountStore>::inspections
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore11inspections(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: *mut i64; // x10
  let mut v2: *mut i64; // x9
  let mut v3: i64; // tmp_ldxn | x11 | x12
  let mut v4: *mut i64; // x11
  
  v1 = *((a1 as i64 + 0x68) as *mut *mut i64);
  v2 = *((a1 as i64 + 0x70) as *mut *mut i64);
  v3 = *v1;
  *v1 = v3 + 1;
  if (0 <= v3 && ((v2 == core::ptr::null_mut__ || (v3 = *v2, *v2 = v3 + 1, 0 <= v3)))) {
    v4 = *((a1 as i64 + 0xc0) as *mut *mut i64);
    v3 = *v4;
    *v4 = v3 + 1;
    if v3 != -1 {
      *a0 = v1 as u64;
      a0[1] = v2 as u64;
      a0[2] = 0xffffffffffffffff;
      a0[3] = v4 as u64;
      *(&mut a0[0xe] as *mut u8) = 0;
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x102f30658) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30658; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore11take_events
// Demangled: <worktree_mount::WorktreeMountStore>::take_events
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore11take_events(mut a0: *mut ()) -> [u8; 16]
{
  let mut v1: [u8; 16]; // tmp
  let mut v2: i64; // x8 | x9
  
  v2 = *((a0 as i64 + 0xb0) as *mut i64);
  if *((v2 + 0x10) as *mut i64) == 0 {
    v1 = *((v2 + 0x18) as *mut [u8; 16]);
    *((v2 + 0x10) as *mut i64) = 0;
    *((v2 + 0x18) as *mut u64) = 0;
    return v1;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10967fa68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30688; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore12shared_mount
// Demangled: <worktree_mount::WorktreeMountStore>::shared_mount
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore12shared_mount(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut u64, mut a3: *mut (), mut a4: *mut [u8; 16]) -> [u8; 16]
{
  let mut v1: *mut *const (); // pc
  let mut v2: [u64; 38]; // stack - 0x540
  let mut v3: [*mut u64; 41]; // stack - 0x410 | x25
  let mut v4: [u8; 304]; // stack - 0x2c8
  let mut v5: [u8; 112]; // stack - 0x170
  let mut v6: u64; // d0 | stack - 0x100
  let mut v7: u64; // stack - 0xd0
  let mut v8: i64; // tmp_ldxn | x8 | x9
  let mut v9: *mut i64; // stack - 0xc8 | x0 | x24
  let mut v10: *mut [u8; 16]; // x0 | x23
  let mut v11: *mut (); // x0 | x22
  let mut v12: [u8; 16]; // x1:x0 | x25
  let mut v13: *mut u64; // x0
  let mut v14: u64; // x8
  let mut v15: *mut i64; // x8
  let mut v16: u64; // x24 | x8
  let mut v17: *mut u64; // stack - 0x410 | x25
  let mut v18: u64; // d0 | q0 | x1 | x25
  let mut v19: i64; // tmp_ldxn | x26 | x8 | x9
  let mut v20: [u8; 16]; // d0 | q0 | x1:x0
  let mut v21: u64; // d1 | q0
  let mut v22: u64; // q1
  let mut v23: u64; // d0 | stack - 0x198
  let mut v24: u64; // q0 | stack - 0x190
  let mut v25: u64; // d1 | stack - 0x188
  let mut v26: u64; // q1 | stack - 0x180
  let mut v27: u64; // q0 | stack - 0xf8
  let mut v28: u64; // d1 | stack - 0xf0
  let mut v29: u64; // q1 | stack - 0xe8
  let mut v30: [u8; 16]; // q0 | stack - 0xe0
  let mut v31: *mut i64; // stack - 0xc8 | x0 | x24
  let mut v32: u64; // stack - 0xc0
  let mut v33: *mut [u8; 16]; // stack - 0xb8 | x0 | x23
  let mut v34: [u8; 16]; // q1 | stack - 0xb0
  let mut v35: [u8; 16]; // q0 | stack - 0xa0
  let mut v36: u64; // d0 | stack - 0x90
  let mut v37: u64; // q0 | stack - 0x88
  let mut v38: u64; // d1 | stack - 0x80
  let mut v39: u64; // q1 | stack - 0x78
  let mut v40: u64; // d0 | stack - 0x70
  let mut v41: u64; // q0 | stack - 0x68
  
  v2[0] = 0;
  v19 = *((a0 as i64 + 0xc0) as *mut i64);
  v16 = *((v19 + 0x10) as *mut u64);
  if 0x7fffffffffffffff <= v16 { // branch-flip
// label_102f30c24:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10967fa80);
// label_102f30c30:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_102f30c3c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x1480);
  }
  else {
    *((v19 + 0x10) as *mut u64) = v16 + 1;
    v9 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_9MountSlotINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBQ_(v19 + 0x18,a2) as *mut i64;
    if v9 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102f308f8 */ panic!("kuna: unstructured goto to label_102f308f8");
    }
    if *v9 != 1 {
      if (v9[4] == *(*a4 as *mut i64) && (*(&mut v9[5] as *mut u8) == *((*a4 as i64 + 8) as *mut u8))) {
        if *(&mut v9[5] as *mut u8) != b'\0' { // branch-flip
          if *((v9 as i64 + 0x31) as *mut i64) == *(&mut a4[1][1] as *mut i64) && *((v9 as i64 + 0x29) as *mut i64) == *((*a4 as i64 + 9) as *mut i64) {
// label_102f30828:
            if ((v9[0xd] == *(&mut a4[4][8] as *mut i64) && v9[0xc] == *(a4[4] as *mut i64) && (v9[8] == *(a4[2] as *mut i64))) && (*(&mut v9[9] as *mut u8) == a4[2][8])) {
              if *(&mut v9[9] as *mut u8) != b'\0' { // branch-flip
                if *((v9 as i64 + 0x51) as *mut i64) == *(&mut a4[3][1] as *mut i64) && *((v9 as i64 + 0x49) as *mut i64) == *(&mut a4[2][9] as *mut i64) {
// label_102f30abc:
                  v15 = v9[1] as *mut i64;
                  if v15 != core::ptr::null_mut__ { // branch-flip
                    v8 = *v15;
                    *v15 = v8 + 1;
                    if v8 < 0 {
                      v1 = SoftwareBreakpoint(1,0x102f30c58) as *mut *const (); // jump-as-call, return-dupe
                      return (*v1)();
                    }
                    v9 = v9[1] as *mut i64;
                  }
                  else {
                    v9 = core::ptr::null_mut__;
                  }
                  v18 = 0xffffffffffffffff;
// label_102f30ae0:
                  *((v19 + 0x10) as *mut i64) = *((v19 + 0x10) as *mut i64) + -1;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount19WorktreeMountRecordEBD_(a3);
                  v15 = a2[4] as *mut i64;
                  v19 = *v15;
                  *v15 = v19 + -1;
                  LORelease();
                  if v19 != 1 { // branch-flip
                    v19 = *(a1[4] as *mut i64);
                    *(a1[4] as *mut i64) = v19 + -1;
                    LORelease();
                    if v19 != 1 {
                      /* kuna: unstructured goto to label_102f30b1c */ panic!("kuna: unstructured goto to label_102f30b1c");
                    }
// label_102f30b9c:
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut a1[4]);
                    v19 = *(a1[5] as *mut i64) + -1;
                    *(a1[5] as *mut i64) = v19;
                    if v19 == 0 {
                      /* kuna: unstructured goto to label_102f30bbc */ panic!("kuna: unstructured goto to label_102f30bbc");
                    }
// label_102f30b34:
                    v19 = *(a1[6] as *mut i64);
                    *(a1[6] as *mut i64) = v19 + -1;
                    LORelease();
                  }
                  else {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a2[4]);
                    v19 = *(a1[4] as *mut i64);
                    *(a1[4] as *mut i64) = v19 + -1;
                    LORelease();
                    if v19 == 1 {
                      /* kuna: unstructured goto to label_102f30b9c */ panic!("kuna: unstructured goto to label_102f30b9c");
                    }
// label_102f30b1c:
                    v19 = *(a1[5] as *mut i64) + -1;
                    *(a1[5] as *mut i64) = v19;
                    if v19 != 0 {
                      /* kuna: unstructured goto to label_102f30b34 */ panic!("kuna: unstructured goto to label_102f30b34");
                    }
// label_102f30bbc:
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCs3D23YHuNlAj_7deltadb6client8TimelineEE9drop_slowB1i_(&mut a1[5]);
                    v19 = *(a1[6] as *mut i64);
                    *(a1[6] as *mut i64) = v19 + -1;
                    LORelease();
                  }
                  if v19 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb9replicate12TypeRegistryE9drop_slowBK_(&mut a1[6]);
                  }
                  v12._8_8_ = v18; // return-dupe
                  v12._0_8_ = v9 as u64;
                  return v12._0_16_;
                }
              }
              else if (*((v9 as i64 + 0x49) as *mut i64) == *(&mut a4[2][9] as *mut i64) && *((v9 as i64 + 0x51) as *mut i64) == *(&mut a4[3][1] as *mut i64)) && *((v9 as i64 + 0x59) as *mut i32) == *(&mut a4[3][9] as *mut i32) {
                /* kuna: unstructured goto to label_102f30abc */ panic!("kuna: unstructured goto to label_102f30abc");
              }
            }
          }
        }
        else if (*((v9 as i64 + 0x29) as *mut i64) == *((*a4 as i64 + 9) as *mut i64) && *((v9 as i64 + 0x31) as *mut i64) == *(&mut a4[1][1] as *mut i64)) && *((v9 as i64 + 0x39) as *mut i32) == *(&mut a4[1][9] as *mut i32) {
          /* kuna: unstructured goto to label_102f30828 */ panic!("kuna: unstructured goto to label_102f30828");
        }
      }
// label_102f30c0c:
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_internal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0xad,0x10967fa98);
      /* kuna: unstructured goto to label_102f30c24 */ panic!("kuna: unstructured goto to label_102f30c24");
    }
    if (v9[3] != *(*a4 as *mut i64) || (*(&mut v9[4] as *mut u8) != *((*a4 as i64 + 8) as *mut u8))) {
      /* kuna: unstructured goto to label_102f30c0c */ panic!("kuna: unstructured goto to label_102f30c0c");
    }
    if *(&mut v9[4] as *mut u8) == b'\0' {
      if (*((v9 as i64 + 0x21) as *mut i64) == *((*a4 as i64 + 9) as *mut i64) && *((v9 as i64 + 0x29) as *mut i64) == *(&mut a4[1][1] as *mut i64)) && *((v9 as i64 + 0x31) as *mut i32) == *(&mut a4[1][9] as *mut i32) {
        /* kuna: unstructured goto to label_102f307a8 */ panic!("kuna: unstructured goto to label_102f307a8");
      }
      /* kuna: unstructured goto to label_102f30c0c */ panic!("kuna: unstructured goto to label_102f30c0c");
    }
    if *((v9 as i64 + 0x29) as *mut i64) != *(&mut a4[1][1] as *mut i64) || *((v9 as i64 + 0x21) as *mut i64) != *((*a4 as i64 + 9) as *mut i64) {
      /* kuna: unstructured goto to label_102f30c0c */ panic!("kuna: unstructured goto to label_102f30c0c");
    }
// label_102f307a8:
    if ((v9[0xc] != *(&mut a4[4][8] as *mut i64) || v9[0xb] != *(a4[4] as *mut i64) || (v9[7] != *(a4[2] as *mut i64))) || (*(&mut v9[8] as *mut u8) != a4[2][8])) {
      /* kuna: unstructured goto to label_102f30c0c */ panic!("kuna: unstructured goto to label_102f30c0c");
    }
    if *(&mut v9[8] as *mut u8) != b'\0' { // branch-flip
      if *((v9 as i64 + 0x49) as *mut i64) != *(&mut a4[3][1] as *mut i64) || *((v9 as i64 + 0x41) as *mut i64) != *(&mut a4[2][9] as *mut i64) {
        /* kuna: unstructured goto to label_102f30c0c */ panic!("kuna: unstructured goto to label_102f30c0c");
      }
    }
    else if (*((v9 as i64 + 0x41) as *mut i64) != *(&mut a4[2][9] as *mut i64) || *((v9 as i64 + 0x49) as *mut i64) != *(&mut a4[3][1] as *mut i64)) || *((v9 as i64 + 0x51) as *mut i32) != *(&mut a4[3][9] as *mut i32) {
      /* kuna: unstructured goto to label_102f30c0c */ panic!("kuna: unstructured goto to label_102f30c0c");
    }
    v17 = v9[2] as *mut u64;
    if (v17 != 0xffffffffffffffff as *mut u64 && (v14 = *v17, v14 != 0)) {
      *v17 = v14 + 1;
      if 0xffffffffffffffff <= v14 {
        v1 = SoftwareBreakpoint(1,0x102f30c58) as *mut *const ();
        return (*v1)();
      }
      v3[0] = v17;
      if __RNvMsk_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeMount10is_stopped(&mut v17[2]) & 1 != 0 {
        v16 = *v17;
        *v17 = v16 - 1;
        if v16 - 1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountE9drop_slowBH_(v3);
        }
        v16 = *((v19 + 0x10) as *mut i64) - 1;
        /* kuna: unstructured goto to label_102f308f8 */ panic!("kuna: unstructured goto to label_102f308f8");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
      if v13 != core::ptr::null_mut__ {
        *v13 = 0xffffffffffffffff;
        v13[1] = v17 as u64;
        v20._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputINtNtB1g_6result6ResultINtNtB1M_2rc2RcNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountENtB3y_10MountErrorEEL_EEE3newCs22YO9kUvf1T_14worktree_mount(v13,0x10967fab0);
        v18 = SUB168(v20._0_16_,8);
        v9 = SUB168(v20._0_16_,0);
        /* kuna: unstructured goto to label_102f30ae0 */ panic!("kuna: unstructured goto to label_102f30ae0");
      }
      /* kuna: unstructured goto to label_102f30c30 */ panic!("kuna: unstructured goto to label_102f30c30");
    }
// label_102f308f8:
    *((v19 + 0x10) as *mut u64) = v16;
    __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v2,a0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
    if v10 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102f30c30 */ panic!("kuna: unstructured goto to label_102f30c30");
    }
    v20._8_8_ = 1;
    v20._0_8_ = 1;
    *v10 = v20._0_16_;
    *(v10[1] as *mut u64) = 0;
    *(&mut v10[1][8] as *mut u64) = 0;
    *(v10[3] as *mut u64) = 0;
    *(&mut v10[3][8] as *mut u64) = 0;
    *(&mut v10[2][8] as *mut u64) = 0;
    *(v10[4] as *mut u16) = 0;
    v8 = *(*v10 as *mut i64);
    *(*v10 as *mut i64) = v8 + 1;
    if v8 < 0 {
      v1 = SoftwareBreakpoint(1,0x102f30c58) as *mut *const ();
      return (*v1)();
    }
    v9 = a2[4] as *mut i64;
    v8 = *v9;
    *v9 = v8 + 1;
    if v8 < 0 {
      v1 = SoftwareBreakpoint(1,0x102f30c58) as *mut *const ();
      return (*v1)();
    }
    v18 = a2[5];
    v23 = *a2;
    v24 = a2[1];
    v25 = a2[2];
    v26 = a2[3];
    memcpy(v4,v2,0x130);
    memcpy(v3,a3,0x148);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1480,0x10) as *mut ();
    if v11 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102f30c3c */ panic!("kuna: unstructured goto to label_102f30c3c");
    }
    memcpy(v11,v3,0x298);
    *((v11 as i64 + 0x298) as *mut *mut i64) = v9;
    *((v11 as i64 + 0x2a0) as *mut u64) = v18;
    v18 = a1[1];
    v21 = a1[2];
    v22 = a1[3];
    *((v11 as i64 + 0x2a8) as *mut u64) = *a1;
    *((v11 as i64 + 0x2b0) as *mut u64) = v18;
    *((v11 as i64 + 0x2b8) as *mut u64) = v21;
    *((v11 as i64 + 0x2c0) as *mut u64) = v22;
    v18 = a1[5];
    *((v11 as i64 + 0x2c8) as *mut u64) = a1[4];
    *((v11 as i64 + 0x2d0) as *mut u64) = v18;
    *((v11 as i64 + 0x2d8) as *mut u64) = a1[6];
    v18 = *(&mut a4[2][8] as *mut u64);
    v21 = *(a4[3] as *mut u64);
    v22 = *(&mut a4[3][8] as *mut u64);
    *((v11 as i64 + 0x300) as *mut u64) = *(a4[2] as *mut u64);
    *((v11 as i64 + 0x308) as *mut u64) = v18;
    *((v11 as i64 + 0x310) as *mut u64) = v21;
    *((v11 as i64 + 0x318) as *mut u64) = v22;
    v18 = *(&mut a4[4][8] as *mut u64);
    *((v11 as i64 + 800) as *mut u64) = *(a4[4] as *mut u64);
    *((v11 as i64 + 0x328) as *mut u64) = v18;
    v18 = *(a4[1] as *mut u64);
    v21 = *(&mut a4[1][8] as *mut u64);
    *((v11 as i64 + 0x2e0) as *mut [u8; 16]) = *a4;
    *((v11 as i64 + 0x2f0) as *mut u64) = v18;
    *((v11 as i64 + 0x2f8) as *mut u64) = v21;
    *((v11 as i64 + 0x330) as *mut *mut [u8; 16]) = v10;
    *((v11 as i64 + 0x338) as *mut u64) = 0;
    *((v11 as i64 + 0x340) as *mut [u8; 16]) = *((a3 as i64 + 0x138) as *mut [u8; 16]);
    *((v11 as i64 + 0x5a8) as *mut u8) = 0;
    v20._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputINtNtB1g_6result6ResultINtNtB1M_2rc2RcNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountENtB3y_10MountErrorEEL_EEE3newCs22YO9kUvf1T_14worktree_mount(v11,0x10967fad0);
    v18 = SUB168(v20._0_16_,8);
    v9 = SUB168(v20._0_16_,0);
    if *((v19 + 0x10) as *mut i64) == 0 {
      *((v19 + 0x10) as *mut u64) = 0xffffffffffffffff;
      v6 = *a2;
      v27 = a2[1];
      v28 = a2[2];
      v29 = a2[3];
      v30._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
      if (v9 != core::ptr::null_mut__ && (v8 = *v9, *v9 = v8 + 1, v8 < 0)) {
        v1 = SoftwareBreakpoint(1,0x102f30c58) as *mut *const ();
        return (*v1)();
      }
      v36 = *(a4[2] as *mut u64);
      v37 = *(&mut a4[2][8] as *mut u64);
      v38 = *(a4[3] as *mut u64);
      v39 = *(&mut a4[3][8] as *mut u64);
      v40 = *(a4[4] as *mut u64);
      v41 = *(&mut a4[4][8] as *mut u64);
      v34._0_16_ = *a4;
      v35._0_16_ = a4[1];
      v32 = 0xffffffffffffffff;
      v33 = v10;
      v7 = 0;
      v31 = v9;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBP_9MountSlotINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBP_(v5,v19 + 0x18,&mut v6,&mut v7);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCs22YO9kUvf1T_14worktree_mount9MountSlotEEBZ_(v5);
      *((v19 + 0x10) as *mut i64) = *((v19 + 0x10) as *mut i64) + 1;
      v12._8_8_ = v18;
      v12._0_8_ = v9 as u64;
      return v12._0_16_;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10967faf0);
  v1 = SoftwareBreakpoint(1,0x102f30c58) as *mut *const ();
  return (*v1)();
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30c58; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore14register_types
// Demangled: <worktree_mount::WorktreeMountStore>::register_types
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore14register_types()
{
  __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import14register_types(); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30c5c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore15allocate_record
// Demangled: <worktree_mount::WorktreeMountStore>::allocate_record
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore15allocate_record(mut a0: *mut u64, mut a1: u64, mut a2: *mut u64, mut a3: *mut u64, mut a4: *mut u64, mut a5: *mut u64)
{
  let mut v1: u64; // q0
  let mut v2: u64; // d1
  let mut v3: u64; // q1
  
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut a0[0x1ae],a1);
  v1 = a2[1];
  v2 = a2[2];
  v3 = a2[3];
  a0[0x1a8] = *a2;
  a0[0x1a9] = v1;
  a0[0x1aa] = v2;
  a0[0x1ab] = v3;
  v1 = a2[5];
  a0[0x1ac] = a2[4];
  a0[0x1ad] = v1;
  v1 = a3[9];
  v2 = a3[10];
  v3 = a3[0xb];
  a0[0x1dc] = a3[8];
  a0[0x1dd] = v1;
  a0[0x1de] = v2;
  a0[0x1df] = v3;
  v1 = a3[0xd];
  a0[0x1e0] = a3[0xc];
  a0[0x1e1] = v1;
  v1 = a3[1];
  v2 = a3[2];
  v3 = a3[3];
  a0[0x1d4] = *a3;
  a0[0x1d5] = v1;
  a0[0x1d6] = v2;
  a0[0x1d7] = v3;
  v1 = a3[5];
  v2 = a3[6];
  v3 = a3[7];
  a0[0x1d8] = a3[4];
  a0[0x1d9] = v1;
  a0[0x1e2] = a3[0xe];
  a0[0x1da] = v2;
  a0[0x1db] = v3;
  v1 = a4[1];
  *a0 = *a4;
  a0[1] = v1;
  v1 = a5[1];
  a0[0x1e3] = *a5;
  a0[0x1e4] = v1;
  a0[0x1e5] = a5[2];
  *(&mut a0[0x1e6] as *mut u8) = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30d0c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore15claim_namespace
// Demangled: <worktree_mount::WorktreeMountStore>::claim_namespace
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore15claim_namespace(mut a0: *mut ())
{
  let mut v1: i64; // x19
  
  v1 = *((a0 as i64 + 0x100) as *mut i64);
  if *((v1 + 0x10) as *mut i64) == 0 {
    *((v1 + 0x10) as *mut u64) = 0xffffffffffffffff;
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountNamespaceuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBP_(v1 + 0x18);
    *((v1 + 0x10) as *mut i64) = *((v1 + 0x10) as *mut i64) + 1;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10967fb08); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30d58; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore17archive_namespace
// Demangled: <worktree_mount::WorktreeMountStore>::archive_namespace
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore17archive_namespace(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64)
{
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1);
  *((a0 as i64 + 0x130) as *mut u64) = a2;
  *((a0 as i64 + 0x138) as *mut u64) = a3;
  *((a0 as i64 + 0x288) as *mut u8) = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30d98; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore17inventory_changes
// Demangled: <worktree_mount::WorktreeMountStore>::inventory_changes
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore17inventory_changes(mut a0: *mut ()) -> [u8; 16]
{
  let mut v1: *mut *const (); // pc
  let mut v2: i64; // tmp_ldxn | x9
  let mut v3: i64; // x8
  
  v3 = *((a0 as i64 + 0xb8) as *mut i64);
  if 0x7fffffffffffffff <= *((v3 + 0x10) as *mut u64) { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10967fb20);
  }
  else {
    *((v3 + 0x10) as *mut u64) = *((v3 + 0x10) as *mut u64) + 1;
    v2 = **((v3 + 0x20) as *mut *mut i64);
    **((v3 + 0x20) as *mut *mut i64) = v2 + 1;
    if 0 <= v2 {
      *((v3 + 0x10) as *mut i64) = *((v3 + 0x10) as *mut i64) + -1;
      return *((v3 + 0x20) as *mut [u8; 16]);
    }
  }
  v1 = SoftwareBreakpoint(1,0x102f30df0) as *mut *const (); // jump-as-call
  return (*v1)();
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30df0; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore17release_namespace
// Demangled: <worktree_mount::WorktreeMountStore>::release_namespace
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore17release_namespace(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64)
{
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1);
  *((a0 as i64 + 0x130) as *mut u64) = a2;
  *((a0 as i64 + 0x138) as *mut u64) = a3;
  *((a0 as i64 + 0x288) as *mut u8) = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30e30; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore17unclaim_namespace
// Demangled: <worktree_mount::WorktreeMountStore>::unclaim_namespace
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore17unclaim_namespace(mut a0: *mut (), mut a1: *mut i64)
{
  let mut v1: *mut i64; // stack - 0x30 | x0
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: u64; // x9
  let mut v4: *mut u64; // x10
  let mut v5: *mut u64; // x10
  let mut v6: u64; // x11
  let mut v7: i64; // x19
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: u64; // stack - 0x28 | x1
  
  v7 = *((a0 as i64 + 0x100) as *mut i64);
  if *((v7 + 0x10) as *mut i64) != 0 {
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10967fb38); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *((v7 + 0x10) as *mut u64) = 0xffffffffffffffff;
  v3 = a1[1];
  v5 = (*a1 + 0x10) as *mut u64;
  if 8 <= v3 { // branch-flip
    v6 = 0;
    v4 = v5;
    loop {
      v5 = &mut v4[1];
      v6 = (*v4 ^ (v6 >> 0x3b | v6 << 5)) * 0x517cc1b727220a95;
      v3 -= 8;
      v4 = v5;
      if !(7 < v3) {
        break;
      }
    }
  }
  else {
    v6 = 0;
  }
  v4 = v5;
  if 4 <= v3 {
    v4 = (v5 as i64 + 4) as *mut u64;
    v6 = (*(v5 as *mut u32) as u64 ^ (v6 >> 0x3b | v6 << 5)) * 0x517cc1b727220a95;
    v3 -= 4;
  }
  while v3 != 0 {
    v5 = (v4 as i64 + 1) as *mut u64;
    v6 = (*(v4 as *mut u8) as u64 ^ (v6 >> 0x3b | v6 << 5)) * 0x517cc1b727220a95;
    v3 -= 1;
    v4 = v5;
  }
  v8 = __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCs22YO9kUvf1T_14worktree_mount14MountNamespaceuEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_uE0EBS_(v7 + 0x18,((v6 >> 0x3b | v6 << 5) ^ 0xff) * 0x517cc1b727220a95,a1);
  v9 = SUB168(v8,8);
  v1 = SUB168(v8,0);
  if v1 != core::ptr::null_mut__ {
    v2 = *v1;
    *v1 = v2 + -1;
    LORelease();
    if v2 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v1);
    }
  }
  *((v7 + 0x10) as *mut i64) = *((v7 + 0x10) as *mut i64) + 1;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f30f34; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore18set_mount_location
// Demangled: <worktree_mount::WorktreeMountStore>::set_mount_location
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore18set_mount_location(mut a0: *mut u64, mut a1: u64, mut a2: *mut u64, mut a3: u64, mut a4: u64, mut a5: *mut (), mut a6: u64, mut a7: *mut u64)
{
  let mut v1: [u8; 312]; // stack - 0x198
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut (); // x0 | x26
  let mut v4: *mut i64; // x21
  let mut v5: *mut i64; // x22
  let mut v6: u64; // q0 | x27
  let mut v7: *mut i64; // x28
  let mut v8: u64; // d1
  let mut v9: u64; // q1
  
  v7 = a2[4] as *mut i64;
  v2 = *v7;
  *v7 = v2 + 1;
  if 0 <= v2 {
    v4 = a2[5] as *mut i64;
    v2 = *v4;
    *v4 = v2 + 1;
    if v2 != -1 {
      v5 = a2[6] as *mut i64;
      v2 = *v5;
      *v5 = v2 + 1;
      if 0 <= v2 {
        __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,a1);
        if 0 <= (a6 as i64) {
          /* kuna: unstructured goto to label_102f30fc4 */ panic!("kuna: unstructured goto to label_102f30fc4");
        }
        v6 = 0;
        loop {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v6,a6);
          a4 = v6;
// label_102f30fc4:
          if a6 == 0 {
            break;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v6 = 1;
          v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1) as *mut ();
          if v3 != core::ptr::null_mut__ {
            memcpy(v3,a5,a6);
// label_102f31004:
            v6 = a7[1];
            a0[3] = *a7;
            a0[4] = v6;
            a0[5] = a7[2];
            memcpy(&mut a0[6],v1,0x130);
            v6 = a2[1];
            v8 = a2[2];
            v9 = a2[3];
            a0[0x2c] = *a2;
            a0[0x2d] = v6;
            a0[0x2e] = v8;
            a0[0x2f] = v9;
            a0[0x30] = v7 as u64;
            a0[0x31] = v4 as u64;
            a0[0x32] = v5 as u64;
            a0[0x33] = a3;
            a0[0x34] = a4;
            *a0 = a6;
            a0[1] = v3 as u64;
            a0[2] = a6;
            *(&mut a0[0x35] as *mut u8) = 0;
            return;
          }
        }
        v3 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_102f31004 */ panic!("kuna: unstructured goto to label_102f31004");
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x102f3106c) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f3106c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore19recorded_namespaces
// Demangled: <worktree_mount::WorktreeMountStore>::recorded_namespaces
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore19recorded_namespaces(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: *mut i64; // x10
  let mut v2: *mut i64; // x9
  let mut v3: i64; // tmp_ldxn | x11
  
  v1 = *((a1 as i64 + 0x68) as *mut *mut i64);
  v2 = *((a1 as i64 + 0x70) as *mut *mut i64);
  v3 = *v1;
  *v1 = v3 + 1;
  if (0 <= v3 && ((v2 == core::ptr::null_mut__ || (v3 = *v2, *v2 = v3 + 1, 0 <= v3)))) {
    *a0 = v1 as u64;
    a0[1] = v2 as u64;
    a0[2] = 0xffffffffffffffff;
    *(&mut a0[0xd] as *mut u8) = 0;
    return;
  }
  (*(SoftwareBreakpoint(1,0x102f310a4) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f310a4; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore20mount_location_state
// Demangled: <worktree_mount::WorktreeMountStore>::mount_location_state
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore20mount_location_state(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: u64, mut a4: *mut u64)
{
  let mut v1: *mut i64; // x10
  let mut v2: *mut i64; // x9
  let mut v3: i64; // tmp_ldxn | x11
  let mut v4: u64; // q0
  let mut v5: u64; // d1
  let mut v6: u64; // q1
  
  v1 = *((a1 as i64 + 0x68) as *mut *mut i64);
  v2 = *((a1 as i64 + 0x70) as *mut *mut i64);
  v3 = *v1;
  *v1 = v3 + 1;
  if (0 <= v3 && ((v2 == core::ptr::null_mut__ || (v3 = *v2, *v2 = v3 + 1, 0 <= v3)))) {
    v4 = a4[1];
    v5 = a4[2];
    v6 = a4[3];
    *a0 = *a4;
    a0[1] = v4;
    a0[2] = v5;
    a0[3] = v6;
    a0[4] = a2;
    a0[5] = a3;
    a0[6] = v1 as u64;
    a0[7] = v2 as u64;
    a0[8] = 0xffffffffffffffff;
    *(&mut a0[9] as *mut u8) = 0;
    *(&mut a0[0x2c] as *mut u8) = 0;
    return;
  }
  (*(SoftwareBreakpoint(1,0x102f310ec) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f310ec; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore20with_separate_events
// Demangled: <worktree_mount::WorktreeMountStore>::with_separate_events
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore20with_separate_events(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: u64; // d0 | stack - 0x170
  let mut v2: *mut i64; // stack - 0xc0 | x9
  let mut v3: u64; // x0 | x22
  let mut v4: *mut [u8; 16]; // x0 | x20
  let mut v5: i64; // x8
  let mut v6: [u8; 16]; // d0 | q0
  let mut v7: u64; // q0 | stack - 0x168
  let mut v8: u64; // stack - 0x160 | x8
  let mut v9: u64; // d0 | stack - 0x158
  let mut v10: u64; // q0 | stack - 0x150
  let mut v11: u64; // d0 | stack - 0x148
  let mut v12: u64; // q0 | stack - 0x140
  let mut v13: u64; // d0 | stack - 0x138
  let mut v14: u64; // q0 | stack - 0x130
  let mut v15: u64; // d0 | stack - 0x128
  let mut v16: u64; // q0 | stack - 0x120
  let mut v17: u64; // d0 | stack - 0x118
  let mut v18: u64; // q0 | stack - 0x110
  let mut v19: u64; // d0 | stack - 0x108
  let mut v20: u64; // q0 | stack - 0x100
  let mut v21: u64; // stack - 0xf8 | x8
  let mut v22: u64; // d0 | stack - 0xf0
  let mut v23: u64; // q0 | stack - 0xe8
  let mut v24: [u8; 16]; // q1 | stack - 0xe0
  let mut v25: u64; // d0 | stack - 0xd0
  let mut v26: u64; // q0 | stack - 0xc8
  let mut v27: u64; // d0 | stack - 0xb8
  let mut v28: u64; // q0 | stack - 0xb0
  let mut v29: u64; // d0 | stack - 0xa8
  let mut v30: u64; // q0 | stack - 0xa0
  let mut v31: u64; // d0 | stack - 0x98
  let mut v32: u64; // q0 | stack - 0x90
  let mut v33: u64; // d0 | stack - 0x88
  let mut v34: u64; // q0 | stack - 0x80
  let mut v35: u64; // d0 | stack - 0x78
  let mut v36: u64; // q0 | stack - 0x70
  let mut v37: u64; // stack - 0x68 | x8
  let mut v38: [u8; 16]; // q0 | stack - 0x60
  let mut v39: u64; // stack - 0x50 | x8
  let mut v40: u8; // stack - 0x48 | w8
  let mut v41: u8; // stack - 0x47 | w8
  
  v3 = __RNvMsd_Cs22YO9kUvf1T_14worktree_mountNtB5_11MountEvents9subscribe(*((a1 as i64 + 0xa8) as *mut u64));
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
  if v4 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v6._8_8_ = 1;
  v6._0_8_ = 1;
  *v4 = v6._0_16_;
  v4[1] = dat_106fe7050;
  *(v4[2] as *mut u64) = v3;
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v1,a1);
  a0[5] = v11;
  a0[6] = v12;
  a0[7] = v13;
  a0[8] = v14;
  a0[9] = v15;
  a0[10] = v16;
  a0[0xb] = v17;
  a0[0xc] = v18;
  a0[3] = v9;
  a0[4] = v10;
  a0[0xd] = v19;
  a0[0xe] = v20;
  a0[0xf] = v21;
  *(&mut a0[0x25] as *mut u8) = v40;
  *a0 = v1;
  a0[1] = v7;
  a0[2] = v8;
  a0[0x10] = v22;
  a0[0x11] = v23;
  *(&mut a0[0x12] as *mut [u8; 16]) = v24._0_16_;
  *((a0 as i64 + 0x129) as *mut u8) = v41;
  a0[0x14] = v25;
  a0[0x15] = v26;
  a0[0x16] = v4 as u64;
  a0[0x17] = v27;
  a0[0x18] = v28;
  a0[0x19] = v29;
  a0[0x1a] = v30;
  a0[0x1b] = v31;
  a0[0x1c] = v32;
  a0[0x1d] = v33;
  a0[0x1e] = v34;
  a0[0x1f] = v35;
  a0[0x20] = v36;
  a0[0x21] = v37;
  *(&mut a0[0x22] as *mut [u8; 16]) = v38._0_16_;
  a0[0x24] = v39;
  v5 = *v2;
  *v2 = v5 + -1;
  if v5 + -1 != 0 {
    return;
  }
  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtBI_6option6OptionINtNtCs5IxHEF41lnq_15futures_channel4mpsc17UnboundedReceiverNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEEEE9drop_slowB2A_(&mut v2);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f3125c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore22join_existing_checkout
// Demangled: <worktree_mount::WorktreeMountStore>::join_existing_checkout
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore22join_existing_checkout(mut a0: *mut u64, mut a1: u64, mut a2: *mut [u8; 16], mut a3: *mut u64, mut a4: *mut i64, mut a5: u64, mut a6: *mut (), mut a7: u64, mut a8: *mut u64)
{
  let mut v1: *mut i64; // d0 | stack - 0x230 | x9
  let mut v2: *mut i64; // q0 | stack - 0x228 | x28
  let mut v3: *mut i64; // stack - 0x220 | x8 | x9
  let mut v4: *mut i64; // stack - 0x1a0 | x8
  let mut v5: u64; // d0 | stack - 0x218
  let mut v6: [u8; 16]; // d0 | q0 | q1 | stack - 0x250
  let mut v7: i64; // tmp_ldxn | x1 | x10 | x8
  let mut v8: *mut (); // x0 | x27
  let mut v9: *mut i64; // stack - 0x220 | x8
  let mut v10: *mut i64; // stack - 0x230 | x9
  let mut v11: *mut i64; // stack - 0x228 | x28
  let mut v12: u64; // x28
  let mut v13: u64; // q0
  let mut v14: u64; // d1
  let mut v15: u64; // q1
  let mut v16: [u8; 16]; // d1 | q0 | q1 | stack - 0x240
  let mut v17: u64; // q0 | stack - 0x210
  let mut v18: u64; // d1 | stack - 0x208
  let mut v19: u64; // q1 | stack - 0x200
  let mut v20: u64; // d0 | stack - 0x1f8
  let mut v21: u64; // q0 | stack - 0x1f0
  let mut v22: u64; // d1 | stack - 0x1e8
  let mut v23: u64; // q1 | stack - 0x1e0
  let mut v24: u64; // d0 | stack - 0x1d8
  let mut v25: u64; // q0 | stack - 0x1d0
  let mut v26: u64; // d1 | stack - 0x1c8
  let mut v27: u64; // q1 | stack - 0x1c0
  let mut v28: u64; // d2 | stack - 0x1b8
  let mut v29: u64; // q2 | stack - 0x1b0
  let mut v30: u64; // stack - 0x1a8 | x8
  let mut v31: *mut i64; // stack - 0x198 | x12
  let mut v32: *mut *mut i64; // stack - 0x190 | x10
  let mut v33: *mut *mut i64; // stack - 0x188 | x11
  let mut v34: *mut *mut i64; // stack - 0x180 | x9
  let mut v35: [u8; 16]; // q0 | ram 0x1096816d0 | stack - 0x178 | x10 | x8
  let mut v36: [u8; 16]; // q1 | ram 0x1096816e0 | stack - 0x168
  let mut v37: i64; // stack - 0x158 | x13
  let mut v38: u64; // stack - 0x150
  
  v10 = *(a2[2] as *mut *mut i64);
  v7 = *v10;
  *v10 = v7 + 1;
  if 0 <= v7 {
    v11 = *(&mut a2[2][8] as *mut *mut i64);
    v7 = *v11;
    *v11 = v7 + 1;
    if v7 != -1 {
      v9 = *(a2[3] as *mut *mut i64);
      v7 = *v9;
      *v9 = v7 + 1;
      if 0 <= v7 {
        v6._0_16_ = *a2;
        v16._0_16_ = a2[1];
        v1 = v10;
        v2 = v11;
        v3 = v9;
        if v11[2] != 0 {
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1096816f0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v32 = &mut v1;
        v33 = &mut v2;
        v34 = &mut v3;
        v11[2] = -1;
        v31 = &mut v11[3];
        v37 = v11[0xb];
        v4 = &mut v9[2];
        v35._0_16_ = dat_1096816d0;
        v36._0_16_ = dat_1096816e0;
        v38 = 0;
        __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(&mut v4);
        if ((v35._0_8_ != 0 && (v35._8_8_ != 0)) && (v7 = v35._8_8_ * 0x21 + 0x29, v7 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35._0_8_ + v35._8_8_ * -0x20 + -0x20,v7,8);
        }
        v11[2] = v11[2] + 1;
        __RNvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB5_7ReplicaNtNtB7_8worktree8WorktreeE7to_stubCs22YO9kUvf1T_14worktree_mount(&mut v5,v6);
        v7 = *a4;
        *a4 = v7 + 1;
        if 0 <= v7 {
          __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,a1);
          if 0 <= (a7 as i64) {
            /* kuna: unstructured goto to label_102f313b0 */ panic!("kuna: unstructured goto to label_102f313b0");
          }
          v12 = 0;
          loop {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v12,a7);
// label_102f313b0:
            if a7 == 0 {
              break;
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v12 = 1;
            v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a7,1) as *mut ();
            if v8 != core::ptr::null_mut__ {
              memcpy(v8,a6,a7);
// label_102f313e4:
              memcpy(&mut a0[6],&mut v4,0x130);
              a0[0x4c] = a4 as u64;
              a0[0x4d] = a5;
              v13 = a3[1];
              v14 = a3[2];
              v15 = a3[3];
              a0[0x2c] = *a3;
              a0[0x2d] = v13;
              a0[0x2e] = v14;
              a0[0x2f] = v15;
              a0[0x30] = a4 as u64;
              a0[0x31] = a5;
              v13 = *((*a2 as i64 + 8) as *mut u64);
              v14 = *(a2[1] as *mut u64);
              v15 = *(&mut a2[1][8] as *mut u64);
              a0[0x32] = *(*a2 as *mut u64);
              a0[0x33] = v13;
              a0[0x34] = v14;
              a0[0x35] = v15;
              a0[0x36] = v5;
              a0[0x37] = v17;
              a0[0x38] = v18;
              a0[0x39] = v19;
              a0[0x3a] = v20;
              a0[0x3b] = v21;
              a0[0x3c] = v22;
              a0[0x3d] = v23;
              a0[0x44] = v30;
              a0[0x40] = v26;
              a0[0x41] = v27;
              a0[0x42] = v28;
              a0[0x43] = v29;
              a0[0x3e] = v24;
              a0[0x3f] = v25;
              a0[0x4b] = v3 as u64;
              a0[0x45] = v6._0_8_;
              a0[0x46] = v6._8_8_;
              a0[0x47] = v16._0_8_;
              a0[0x48] = v16._8_8_;
              a0[0x49] = v1 as u64;
              a0[0x4a] = v2 as u64;
              *a0 = a7;
              a0[1] = v8 as u64;
              a0[2] = a7;
              a0[5] = a8[2];
              v13 = a8[1];
              a0[3] = *a8;
              a0[4] = v13;
              *(&mut a0[0xd3] as *mut u8) = 0;
              return;
            }
          }
          v8 = 0x1 as *mut ();
          /* kuna: unstructured goto to label_102f313e4 */ panic!("kuna: unstructured goto to label_102f313e4");
        }
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x102f314a0) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f314ac; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore22reclaim_idle_namespace
// Demangled: <worktree_mount::WorktreeMountStore>::reclaim_idle_namespace
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore22reclaim_idle_namespace(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64)
{
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1);
  *((a0 as i64 + 0x130) as *mut u64) = a2;
  *((a0 as i64 + 0x138) as *mut u64) = a3;
  *((a0 as i64 + 0x518) as *mut u8) = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f314ec; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore22register_mount_request
// Demangled: <worktree_mount::WorktreeMountStore>::register_mount_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore22register_mount_request(mut a0: *mut (), mut a1: *mut (), mut a2: *mut [u8; 16], mut a3: *mut [u8; 16])
{
  let mut v1: u8; // tmp
  let mut v2: [u8; 96]; // stack - 0x150
  let mut v3: [u8; 16]; // q0 | q1 | stack - 0xc0 | x10 | x13 | x9
  let mut v4: u64; // d0 | stack - 0xf0
  let mut v5: i64; // d0 | q0 | ram 0x10967f200 | stack - 0x70 | stack - 0xc0 | tmp_ldxn | x26 | x8 | x9
  let mut v6: i64; // d0 | d1 | ram 0x10967f208 | tmp_ldxn | x13 | x8
  let mut v7: *mut i64; // x0 | x10
  let mut v8: *mut i64; // x8
  let mut v9: i64; // x9
  let mut v10: *mut i64; // x10
  let mut v11: u64; // x11
  let mut v12: u64; // x12
  let mut v13: u64; // x12
  let mut v14: u64; // d0 | x14
  let mut v15: u64; // x14
  let mut v16: u64; // d0 | x15
  let mut v17: *mut [u8; 16]; // x20
  let mut v18: *mut [u8; 16]; // x21
  let mut v19: *mut (); // x22
  let mut v20: *mut i64; // stack - 0xd0 | x23
  let mut v21: u64; // stack - 0xc8 | x24
  let mut v22: i64; // x25
  let mut v23: i64; // d0 | q1 | ram 0x10967f210
  let mut v24: u64; // d0 | q0
  let mut v25: u64; // d1 | q0
  let mut v26: u64; // d1 | q1
  let mut v27: u64; // q1
  let mut v28: u64; // q2
  let mut v29: u64; // d3
  let mut v30: u64; // q3
  let mut v31: u64; // q0 | stack - 0xe8
  let mut v32: u64; // d1 | stack - 0xe0
  let mut v33: u64; // q1 | stack - 0xd8
  let mut v34: *mut i64; // stack - 0xd0 | x23
  let mut v35: u64; // stack - 0xc8 | x24
  let mut v36: [u8; 16]; // q0 | q1 | stack - 0xb0 | x11 | x8
  let mut v37: u64; // d0 | stack - 0xa0
  let mut v38: u64; // q0 | stack - 0x98
  let mut v39: u64; // d1 | stack - 0x90
  let mut v40: u64; // q1 | stack - 0x88
  let mut v41: u64; // d0 | stack - 0x80
  let mut v42: u64; // q0 | stack - 0x78
  let mut v43: i64; // stack - 0x70 | x26
  let mut v44: u64; // stack - 0x68
  
  v22 = *((a1 as i64 + 0xf0) as *mut i64);
  if *((v22 + 0x10) as *mut i64) != 0 {
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10967fb68);
    a2 = v17;
    a3 = v18;
    a1 = v19;
    /* kuna: unstructured goto to label_102f317f0 */ panic!("kuna: unstructured goto to label_102f317f0");
  }
  *((v22 + 0x10) as *mut u64) = 0xffffffffffffffff;
  v20 = *(a2[2] as *mut *mut i64);
  v21 = *(&mut a2[2][8] as *mut u64);
  v5 = *v20;
  *v20 = v5 + 1;
  if v5 < 0 {
    (*(SoftwareBreakpoint(1,0x102f31844) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountNamespaceINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB3q_E11rustc_entryB11_(v3,v22 + 0x18,v20,v21);
  if v3._0_8_ == 0 {
    /* kuna: unstructured goto to label_102f315ec */ panic!("kuna: unstructured goto to label_102f315ec");
  }
  v7 = *v36._0_8_ as *mut i64;
  v12 = *(&mut (v36._0_8_ as u64)[1] as *mut u64);
  v14 = v12 & v36._8_8_;
  v5 = *((v7 as i64 + v14) as *mut i64);
  v16 = CONCAT17(-(v5 < 0),CONCAT16(-((((v5 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v5 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v5 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v5 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v5 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v5 as u64) >> 8) as u8) < b'\0'),-((v5 as u8) < b'\0'))))))));
  v5 = v3._0_8_;
  if v16 == 0 {
    /* kuna: unstructured goto to label_102f317fc */ panic!("kuna: unstructured goto to label_102f317fc");
  }
  loop {
    v16 = (v16 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v16 & 0x5555555555555555) << 1;
    v16 = (v16 & 0xcccccccccccccccc) >> 2 | (v16 & 0x3333333333333333) << 2;
    v16 = (v16 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v16 & 0xf0f0f0f0f0f0f0f) << 4;
    v16 = (v16 & 0xff00ff00ff00ff00) >> 8 | (v16 & 0xff00ff00ff00ff) << 8;
    v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
    v16 = v14 + ((LZCOUNT(v16 >> 0x20 | v16 << 0x20) as u64) >> 3) & v12;
    v14 = *((v7 as i64 + v16) as *mut u8) as u64;
    if b'\0' <= *((v7 as i64 + v16) as *mut u8) {
      v6 = *v7;
      v14 = CONCAT17(-(v6 < 0),CONCAT16(-((((v6 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v6 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v6 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v6 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v6 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v6 as u64) >> 8) as u8) < b'\0'),-((v6 as u8) < b'\0'))))))));
      v14 = (v14 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v14 & 0x5555555555555555) << 1;
      v14 = (v14 & 0xcccccccccccccccc) >> 2 | (v14 & 0x3333333333333333) << 2;
      v14 = (v14 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v14 & 0xf0f0f0f0f0f0f0f) << 4;
      v14 = (v14 & 0xff00ff00ff00ff00) >> 8 | (v14 & 0xff00ff00ff00ff) << 8;
      v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
      v16 = (LZCOUNT(v14 >> 0x20 | v14 << 0x20) as u64) >> 3;
      v14 = *((v7 as i64 + v16) as *mut u8) as u64;
    }
    v1 = (v36._8_8_ >> 0x38) as u8;
    *((v7 as i64 + v16) as *mut u8) = v1 >> 1;
    *((v7 as i64 + (v16 - 8 & v12) + 8) as *mut u8) = v1 >> 1;
    v7 = &mut v7[v16 * -6];
    v7[-6] = v5;
    v7[-5] = v3._8_8_ as i64;
    v23 = dat_10967f210;
    v6 = dat_10967f208;
    v5 = dat_10967f200;
    v7[-4] = dat_10967f1f8;
    v7[-3] = v5;
    v7[-2] = v6;
    v7[-1] = v23;
    v36._0_8_[2] = v36._0_8_[2] - (v14 & 1);
    v36._0_8_[3] = v36._0_8_[3] + 1;
    v3._8_8_ = v7;
// label_102f315ec:
    v7 = &mut v3._8_8_[-4];
    v3._0_16_ = *a2;
    v36._0_16_ = a2[1];
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs22YO9kUvf1T_14worktree_mount(v7,v3);
    *((v22 + 0x10) as *mut i64) = *((v22 + 0x10) as *mut i64) + 1;
    v22 = *((a1 as i64 + 200) as *mut i64);
    if *((v22 + 0x10) as *mut i64) == 0 {
      break;
    }
// label_102f317f0:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10967fb50);
    v36._0_8_ = v8;
    v5 = v9;
    v7 = v10;
    v36._8_8_ = v11;
    v12 = v13;
    v14 = v15;
// label_102f317fc:
    v6 = 8;
    loop {
      v14 = v14 + v6 & v12;
      v23 = *((v7 as i64 + v14) as *mut i64);
      v16 = CONCAT17(-(v23 < 0),CONCAT16(-((((v23 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v23 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v23 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v23 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v23 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v23 as u64) >> 8) as u8) < b'\0'),-((v23 as u8) < b'\0'))))))));
      v6 += 8;
      if !(v16 == 0) {
        break;
      }
    }
  }
  *((v22 + 0x10) as *mut u64) = 0xffffffffffffffff;
  v7 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_12MountRequestINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBQ_(v22 + 0x18,a2) as *mut i64;
  if ((v7 != core::ptr::null_mut__ && (*v7 == *(*a3 as *mut i64))) && (*(&mut v7[1] as *mut u8) == *((*a3 as i64 + 8) as *mut u8))) {
    if *(&mut v7[1] as *mut u8) != b'\0' { // branch-flip
      if *((v7 as i64 + 0x11) as *mut i64) == *(&mut a3[1][1] as *mut i64) && *((v7 as i64 + 9) as *mut i64) == *((*a3 as i64 + 9) as *mut i64) {
// label_102f3169c:
        if ((v7[9] == *(&mut a3[4][8] as *mut i64) && v7[8] == *(a3[4] as *mut i64) && (v7[4] == *(a3[2] as *mut i64))) && (*(&mut v7[5] as *mut u8) == a3[2][8])) {
          if *(&mut v7[5] as *mut u8) != b'\0' { // branch-flip
            if *((v7 as i64 + 0x31) as *mut i64) == *(&mut a3[3][1] as *mut i64) && *((v7 as i64 + 0x29) as *mut i64) == *(&mut a3[2][9] as *mut i64) {
// label_102f316f0:
              v5 = v7[10];
              v7[0xb] = v7[0xb] + 1;
              /* kuna: unstructured goto to label_102f31784 */ panic!("kuna: unstructured goto to label_102f31784");
            }
          }
          else if (*((v7 as i64 + 0x29) as *mut i64) == *(&mut a3[2][9] as *mut i64) && *((v7 as i64 + 0x31) as *mut i64) == *(&mut a3[3][1] as *mut i64)) && *((v7 as i64 + 0x39) as *mut i32) == *(&mut a3[3][9] as *mut i32) {
            /* kuna: unstructured goto to label_102f316f0 */ panic!("kuna: unstructured goto to label_102f316f0");
          }
        }
      }
    }
    else if (*((v7 as i64 + 9) as *mut i64) == *((*a3 as i64 + 9) as *mut i64) && *((v7 as i64 + 0x11) as *mut i64) == *(&mut a3[1][1] as *mut i64)) && *((v7 as i64 + 0x19) as *mut i32) == *(&mut a3[1][9] as *mut i32) {
      /* kuna: unstructured goto to label_102f3169c */ panic!("kuna: unstructured goto to label_102f3169c");
    }
  }
  v5 = *((*((a1 as i64 + 0xd0) as *mut i64) + 0x10) as *mut i64) + 1;
  *((*((a1 as i64 + 0xd0) as *mut i64) + 0x10) as *mut i64) = v5;
  v6 = *v20;
  *v20 = v6 + 1;
  if v6 < 0 {
    (*(SoftwareBreakpoint(1,0x102f31844) as *mut *const ()))();
    return;
  }
  v4 = *(*a2 as *mut u64);
  v31 = *((*a2 as i64 + 8) as *mut u64);
  v32 = *(a2[1] as *mut u64);
  v33 = *(&mut a2[1][8] as *mut u64);
  v37 = *(a3[2] as *mut u64);
  v38 = *(&mut a3[2][8] as *mut u64);
  v39 = *(a3[3] as *mut u64);
  v40 = *(&mut a3[3][8] as *mut u64);
  v41 = *(a3[4] as *mut u64);
  v42 = *(&mut a3[4][8] as *mut u64);
  v3._0_16_ = *a3;
  v36._0_16_ = a3[1];
  v44 = 1;
  v34 = v20;
  v35 = v21;
  v43 = v5;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBP_12MountRequestINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBP_(v2,v22 + 0x18,&mut v4,v3);
// label_102f31784:
  *((v22 + 0x10) as *mut i64) = *((v22 + 0x10) as *mut i64) + 1;
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1);
  v24 = *((*a2 as i64 + 8) as *mut u64);
  v25 = *(a2[1] as *mut u64);
  v26 = *(&mut a2[1][8] as *mut u64);
  *((a0 as i64 + 0x130) as *mut u64) = *(*a2 as *mut u64);
  *((a0 as i64 + 0x138) as *mut u64) = v24;
  *((a0 as i64 + 0x140) as *mut u64) = v25;
  *((a0 as i64 + 0x148) as *mut u64) = v26;
  v24 = *(a3[2] as *mut u64);
  v25 = *(&mut a3[2][8] as *mut u64);
  v26 = *(a3[3] as *mut u64);
  v27 = *(&mut a3[3][8] as *mut u64);
  v29 = *(*a3 as *mut u64);
  v30 = *((*a3 as i64 + 8) as *mut u64);
  v28 = *(&mut a3[1][8] as *mut u64);
  *((a0 as i64 + 0x170) as *mut u64) = *(a3[1] as *mut u64);
  *((a0 as i64 + 0x178) as *mut u64) = v28;
  *((a0 as i64 + 0x180) as *mut u64) = v24;
  *((a0 as i64 + 0x188) as *mut u64) = v25;
  v24 = *(a3[4] as *mut u64);
  v25 = *(&mut a3[4][8] as *mut u64);
  *((a0 as i64 + 400) as *mut u64) = v26;
  *((a0 as i64 + 0x198) as *mut u64) = v27;
  *((a0 as i64 + 0x1a0) as *mut u64) = v24;
  *((a0 as i64 + 0x1a8) as *mut u64) = v25;
  v24 = *(&mut a2[2][8] as *mut u64);
  *((a0 as i64 + 0x150) as *mut u64) = *(a2[2] as *mut u64);
  *((a0 as i64 + 0x158) as *mut u64) = v24;
  *((a0 as i64 + 0x160) as *mut u64) = v29;
  *((a0 as i64 + 0x168) as *mut u64) = v30;
  *((a0 as i64 + 0x1b0) as *mut i64) = v5;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31844; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore22release_worktree_mount
// Demangled: <worktree_mount::WorktreeMountStore>::release_worktree_mount
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore22release_worktree_mount(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64, mut a4: *mut u64)
{
  let mut v1: u64; // q0
  let mut v2: u64; // d1
  let mut v3: u64; // q1
  
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1);
  *((a0 as i64 + 0x150) as *mut u64) = a2;
  *((a0 as i64 + 0x158) as *mut u64) = a3;
  v1 = a4[1];
  v2 = a4[2];
  v3 = a4[3];
  *((a0 as i64 + 0x130) as *mut u64) = *a4;
  *((a0 as i64 + 0x138) as *mut u64) = v1;
  *((a0 as i64 + 0x140) as *mut u64) = v2;
  *((a0 as i64 + 0x148) as *mut u64) = v3;
  *((a0 as i64 + 0x438) as *mut u8) = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31890; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore23leave_existing_checkout
// Demangled: <worktree_mount::WorktreeMountStore>::leave_existing_checkout
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore23leave_existing_checkout(mut a0: *mut u64, mut a1: u64, mut a2: *mut [u8; 16], mut a3: *mut u64, mut a4: *mut i64, mut a5: u64, mut a6: *mut (), mut a7: u64)
{
  let mut v1: *mut i64; // d0 | stack - 0x1b0 | x9
  let mut v2: *mut i64; // q0 | stack - 0x1a8 | x27
  let mut v3: [*mut i64; 2]; // stack - 0x1a0 | x8
  let mut v4: *mut i64; // stack - 0x190 | x8
  let mut v5: i64; // tmp_ldxn | x1 | x10 | x8
  let mut v6: *mut (); // x0 | x26
  let mut v7: *mut i64; // stack - 0x1a0 | x8
  let mut v8: *mut i64; // stack - 0x1b0 | x9
  let mut v9: *mut i64; // stack - 0x1a8 | x27
  let mut v10: u64; // x27
  let mut v11: [u8; 16]; // q0 | stack - 0x1c0
  let mut v12: u64; // q0
  let mut v13: u64; // d1
  let mut v14: [u8; 16]; // q1 | stack - 0x1d0
  let mut v15: u64; // q1
  let mut v16: u64; // d0 | stack - 0x1d0
  let mut v17: u64; // q0 | stack - 0x1c8
  let mut v18: u64; // d1 | stack - 0x1c0
  let mut v19: u64; // q1 | stack - 0x1b8
  let mut v20: *mut i64; // stack - 0x188 | x12
  let mut v21: *mut *mut i64; // stack - 0x180 | x10
  let mut v22: *mut *mut i64; // stack - 0x178 | x11
  let mut v23: *mut *mut i64; // stack - 0x170 | x9
  let mut v24: [u8; 16]; // q0 | ram 0x1096816d0 | stack - 0x168 | x10 | x8
  let mut v25: [u8; 16]; // q1 | ram 0x1096816e0 | stack - 0x158
  let mut v26: i64; // stack - 0x148 | x13
  let mut v27: u64; // stack - 0x140
  
  v8 = *(a2[2] as *mut *mut i64);
  v5 = *v8;
  *v8 = v5 + 1;
  if 0 <= v5 {
    v9 = *(&mut a2[2][8] as *mut *mut i64);
    v5 = *v9;
    *v9 = v5 + 1;
    if v5 != -1 {
      v7 = *(a2[3] as *mut *mut i64);
      v5 = *v7;
      *v7 = v5 + 1;
      if 0 <= v5 {
        v14 = *a2;
        v11 = a2[1];
        v1 = v8;
        v2 = v9;
        v3[0] = v7;
        if v9[2] != 0 {
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1096816f0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v9[2] = -1;
        v24._0_16_ = dat_1096816d0;
        v21 = &mut v1;
        v22 = &mut v2;
        v23 = v3;
        v20 = &mut v9[3];
        v26 = v9[0xb];
        v4 = &mut v7[2];
        v25._0_16_ = dat_1096816e0;
        v27 = 0;
        __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(&mut v4);
        if ((v24._0_8_ != 0 && (v24._8_8_ != 0)) && (v5 = v24._8_8_ * 0x21 + 0x29, v5 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24._0_8_ + v24._8_8_ * -0x20 + -0x20,v5,8);
        }
        v9[2] = v9[2] + 1;
        v5 = *a4;
        *a4 = v5 + 1;
        if 0 <= v5 {
          __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,a1);
          if 0 <= (a7 as i64) {
            /* kuna: unstructured goto to label_102f319d4 */ panic!("kuna: unstructured goto to label_102f319d4");
          }
          v10 = 0;
          loop {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,a7);
// label_102f319d4:
            if a7 == 0 {
              break;
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v10 = 1;
            v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a7,1) as *mut ();
            if v6 != core::ptr::null_mut__ {
              memcpy(v6,a6,a7);
// label_102f31a08:
              v12 = *((*a2 as i64 + 8) as *mut u64);
              v13 = *(a2[1] as *mut u64);
              v15 = *(&mut a2[1][8] as *mut u64);
              a0[0x29] = *(*a2 as *mut u64);
              a0[0x2a] = v12;
              a0[0x2b] = v13;
              a0[0x2c] = v15;
              v12 = a3[1];
              v13 = a3[2];
              v15 = a3[3];
              a0[0x2d] = *a3;
              a0[0x2e] = v12;
              a0[0x2f] = v13;
              a0[0x30] = v15;
              memcpy(&mut a0[3],&mut v4,0x130);
              a0[0x3e] = a4 as u64;
              a0[0x3f] = a5;
              v12 = a3[1];
              v13 = a3[2];
              v15 = a3[3];
              a0[0x31] = *a3;
              a0[0x32] = v12;
              a0[0x33] = v13;
              a0[0x34] = v15;
              a0[0x35] = a4 as u64;
              a0[0x36] = a5;
              v16 = SUB168(v14,0);
              v17 = SUB168(v14,8);
              v18 = SUB168(v11,0);
              v19 = SUB168(v11,8);
              a0[0x37] = v16;
              a0[0x38] = v17;
              a0[0x39] = v18;
              a0[0x3a] = v19;
              a0[0x3b] = v1 as u64;
              a0[0x3c] = v2 as u64;
              a0[0x3d] = v3[0] as u64;
              *a0 = a7;
              a0[1] = v6 as u64;
              a0[2] = a7;
              *(&mut a0[0xbf] as *mut u8) = 0;
              return;
            }
          }
          v6 = 0x1 as *mut ();
          /* kuna: unstructured goto to label_102f31a08 */ panic!("kuna: unstructured goto to label_102f31a08");
        }
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x102f31a90) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31a9c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore23legacy_root_history_ids
// Demangled: <worktree_mount::WorktreeMountStore>::legacy_root_history_ids
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore23legacy_root_history_ids()
{
  __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import11history_ids(); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31aa0; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore24branch_names_by_location
// Demangled: <worktree_mount::WorktreeMountStore>::branch_names_by_location
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore24branch_names_by_location(mut a0: *mut (), mut a1: u64, mut a2: *mut u64)
{
  let mut v1: u64; // q0
  
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1);
  v1 = a2[1];
  *((a0 as i64 + 0x130) as *mut u64) = *a2;
  *((a0 as i64 + 0x138) as *mut u64) = v1;
  *((a0 as i64 + 0x188) as *mut u8) = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31ad8; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore24try_claim_idle_namespace
// Demangled: <worktree_mount::WorktreeMountStore>::try_claim_idle_namespace
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore24try_claim_idle_namespace(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut i64, mut a3: u64) // return-dupe
{
  let mut v1: *mut i64; // stack - 0x68 | x1 | x8
  let mut v2: i64; // stack - 0x58 | x8
  let mut v3: [*mut i64; 2]; // stack - 0x50 | x8
  let mut v4: i64; // tmp_ldxn | x22 | x8
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: *mut i64; // x0 | x20
  let mut v7: *mut u64; // x0
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: u64; // stack - 0x60 | x2 | x9
  
  v1 = a2;
  v9 = a3;
  if (*((a1 as i64 + 0x128) as *mut u8) & 1 != 0 || (*((*((a1 as i64 + 0x18) as *mut i64) + 0x5d8) as *mut u8) == 0x1)) {
// label_102f31b28:
    *a0 = 0xfffffffffffffffe;
    v4 = *a2;
    *a2 = v4 + -1;
    LORelease();
    if v4 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v1);
    return;
  }
  if __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore35idle_namespace_has_active_consumers(a1,&mut v1) != 0 {
    a2 = v1;
    /* kuna: unstructured goto to label_102f31b28 */ panic!("kuna: unstructured goto to label_102f31b28");
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut i64;
  if v6 != core::ptr::null_mut__ { // branch-flip
    *v6 = 1;
    v6[1] = 1;
    v6[2] = 0;
    *(&mut v6[4] as *mut u8) = 0;
    v6[5] = 0;
    *(&mut v6[7] as *mut u8) = 0;
    *(&mut v6[8] as *mut u16) = 0;
    *((v6 as i64 + 0x42) as *mut u8) = 0;
    v4 = *v6;
    *v6 = v4 + 1;
    if v4 < 0 {
      (*(SoftwareBreakpoint(1,0x102f31cec) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut u64;
    if v7 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102f31cc4 */ panic!("kuna: unstructured goto to label_102f31cc4");
    }
    *v7 = v6 as u64;
    v8 = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputuEL_EEE3newCs22YO9kUvf1T_14worktree_mount(v7,0x10967fb98);
    v4 = *((a1 as i64 + 0xe0) as *mut i64);
    if *((v4 + 0x10) as *mut i64) != 0 {
      /* kuna: unstructured goto to label_102f31cd0 */ panic!("kuna: unstructured goto to label_102f31cd0");
    }
    *((v4 + 0x10) as *mut u64) = 0xffffffffffffffff;
    v5 = *v1;
    *v1 = v5 + 1;
    if v5 < 0 {
      (*(SoftwareBreakpoint(1,0x102f31cec) as *mut *const ()))();
      return;
    }
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountNamespaceINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB2H_6future6future6Futurep6OutputuEL_EEEINtNtB2H_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBP_(&mut v2,v4 + 0x18,v1,v9,SUB168(v8,0),SUB168(v8,8));
    if (v2 != 0 && (__RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEENtNtNtB1X_3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v3), v3[0] != core::ptr::null_mut__)) {
      v5 = *v3[0];
      *v3[0] = v5 + -1;
      LORelease();
      if v5 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtB7_5boxed3BoxDNtNtNtB1N_6future6future6Futurep6OutputuEL_EEEE9drop_slowCs22YO9kUvf1T_14worktree_mount(v3);
      }
    }
    *((v4 + 0x10) as *mut i64) = *((v4 + 0x10) as *mut i64) + 1;
    v4 = *((a1 as i64 + 0xe8) as *mut i64);
    if *((v4 + 0x10) as *mut i64) == 0 {
      *((v4 + 0x10) as *mut u64) = 0xffffffffffffffff;
      v5 = *v1;
      *v1 = v5 + 1;
      if 0 <= v5 {
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountNamespaceuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBP_(v4 + 0x18,v1,v9);
        *((v4 + 0x10) as *mut i64) = *((v4 + 0x10) as *mut i64) + 1;
        __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1);
        a0[0x26] = v1 as u64;
        a0[0x27] = v9;
        a0[0x28] = v6 as u64;
        return;
      }
      (*(SoftwareBreakpoint(1,0x102f31cec) as *mut *const ()))();
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_102f31cc4:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
// label_102f31cd0:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10967fbd0);
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10967fbb8);
  (*(SoftwareBreakpoint(1,0x102f31cec) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31cec; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore25restore_existing_checkout
// Demangled: <worktree_mount::WorktreeMountStore>::restore_existing_checkout
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore25restore_existing_checkout(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: u64)
{
  __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore35mount_existing_checkout_with_intent(a0,a1,a2,a3,a4,a5,a6,a7,0);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31d2c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore26existing_checkout_bindings
// Demangled: <worktree_mount::WorktreeMountStore>::existing_checkout_bindings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore26existing_checkout_bindings(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut u64)
{
  let mut v1: *mut i64; // x9
  let mut v2: *mut i64; // x10
  let mut v3: i64; // tmp_ldxn | x11
  let mut v4: u64; // q0
  
  v1 = *((a1 as i64 + 0x68) as *mut *mut i64);
  v2 = *((a1 as i64 + 0x70) as *mut *mut i64);
  v3 = *v1;
  *v1 = v3 + 1;
  if (0 <= v3 && ((v2 == core::ptr::null_mut__ || (v3 = *v2, *v2 = v3 + 1, 0 <= v3)))) {
    a0[4] = v2 as u64;
    a0[5] = 0xffffffffffffffff;
    v4 = a2[1];
    *a0 = *a2;
    a0[1] = v4;
    a0[2] = a2[2];
    a0[3] = v1 as u64;
    *(&mut a0[6] as *mut u8) = 0;
    return;
  }
  (*(SoftwareBreakpoint(1,0x102f31d70) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31d70; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore30take_mount_slots_for_namespace
// Demangled: <worktree_mount::WorktreeMountStore>::take_mount_slots_for_namespace
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore30take_mount_slots_for_namespace(mut a0: u64, mut a1: *mut (), mut a2: u64)
{
  let mut v1: u64; // stack - 0x68 | x9
  let mut v2: *mut i64; // stack - 0x50 | stack - 0x60 | x11 | x8 | x9
  let mut v3: i64; // stack - 0x78 | x10
  let mut v4: i64; // x8 | x9
  let mut v5: i64; // d0
  let mut v6: *mut i64; // stack - 0x70 | x8 | x9
  let mut v7: *mut i64; // stack - 0x60 | x8
  let mut v8: i64; // stack - 0x58 | x10
  let mut v9: *mut i64; // stack - 0x48 | stack - 0x60 | x12 | x8
  let mut v10: *mut i64; // stack - 0x40 | x11
  let mut v11: *mut i64; // stack - 0x38 | x10
  let mut v12: *mut i64; // stack - 0x30 | x8
  let mut v13: u64; // stack - 0x28 | x1
  
  v4 = *((a1 as i64 + 0xc0) as *mut i64);
  v6 = (v4 + 0x10) as *mut i64;
  if *v6 == 0 {
    *((v4 + 0x10) as *mut u64) = 0xffffffffffffffff;
    v3 = v4 + 0x18;
    v2 = *((v4 + 0x18) as *mut *mut i64);
    v11 = (v2 as i64 + *((v4 + 0x20) as *mut i64) + 1) as i64;
    v10 = &mut v2[1];
    v5 = *v2;
    v9 = (CONCAT17(-(0 <= v5),CONCAT16(-(b'\0' <= (((v5 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v5 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v5 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v5 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v5 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v5 as u64) >> 8) as u8)),-(b'\0' <= (v5 as u8))))))))) & 0x8080808080808080) as u64;
    v12 = *((v4 + 0x30) as *mut *mut i64);
    v13 = a2;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtB2n_6filter6FilterINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4KeysB11_NtB13_9MountSlotENCNvMse_B13_NtB13_18WorktreeMountStore30take_mount_slots_for_namespace0EEE9from_iterB13_(&mut v1,&mut v2);
    v11 = &mut v7[v8 * 6];
    v2 = v7;
    v9 = v7;
    v10 = v1 as *mut i64;
    v12 = &mut v3;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs22YO9kUvf1T_14worktree_mount9MountSlotEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB4_9into_iter8IntoIterNtB13_14MountRecordKeyENCNvMse_B13_NtB13_18WorktreeMountStore30take_mount_slots_for_namespaces_0EE9from_iterB13_(a0,&mut v2);
    *v6 = *v6 + 1;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10967fbe8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31e3c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore33archive_namespace_under_exclusion
// Demangled: <worktree_mount::WorktreeMountStore>::archive_namespace_under_exclusion
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore33archive_namespace_under_exclusion(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64)
{
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1);
  *((a0 as i64 + 0x130) as *mut u64) = a2;
  *((a0 as i64 + 0x138) as *mut u64) = a3;
  *((a0 as i64 + 0x140) as *mut u8) = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31e7c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore33release_existing_checkout_binding
// Demangled: <worktree_mount::WorktreeMountStore>::release_existing_checkout_binding
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore33release_existing_checkout_binding(mut a0: *mut u64, mut a1: u64, mut a2: *mut u64, mut a3: u64, mut a4: u64, mut a5: *mut u64)
{
  let mut v1: u64; // q0
  let mut v2: u64; // d1
  let mut v3: u64; // q1
  
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut a0[3],a1);
  a0[0x38] = a3;
  a0[0x39] = a4;
  v1 = a5[1];
  *a0 = *a5;
  a0[1] = v1;
  a0[2] = a5[2];
  v1 = a2[9];
  v2 = a2[10];
  v3 = a2[0xb];
  a0[0x31] = a2[8];
  a0[0x32] = v1;
  a0[0x33] = v2;
  a0[0x34] = v3;
  v1 = a2[0xd];
  a0[0x35] = a2[0xc];
  a0[0x36] = v1;
  a0[0x37] = a2[0xe];
  v1 = a2[1];
  v2 = a2[2];
  v3 = a2[3];
  a0[0x29] = *a2;
  a0[0x2a] = v1;
  a0[0x2b] = v2;
  a0[0x2c] = v3;
  v1 = a2[5];
  v2 = a2[6];
  v3 = a2[7];
  a0[0x2d] = a2[4];
  a0[0x2e] = v1;
  a0[0x2f] = v2;
  a0[0x30] = v3;
  *(&mut a0[200] as *mut u8) = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31f08; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore34set_repository_location_preference
// Demangled: <worktree_mount::WorktreeMountStore>::set_repository_location_preference
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore34set_repository_location_preference(mut a0: *mut u64, mut a1: u64, mut a2: *mut u64, mut a3: *mut u64)
{
  let mut v1: u64; // q0
  
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut a0[3],a1);
  v1 = a3[1];
  *a0 = *a3;
  a0[1] = v1;
  a0[2] = a3[2];
  v1 = a2[1];
  a0[0x29] = *a2;
  a0[0x2a] = v1;
  *(&mut a0[0x2e] as *mut u8) = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f31f60; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore35idle_namespace_has_active_consumers
// Demangled: <worktree_mount::WorktreeMountStore>::idle_namespace_has_active_consumers
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore35idle_namespace_has_active_consumers(mut a0: *mut (), mut a1: *mut i64) -> u64 // return-dupe
{
  let mut v1: i64; // x28
  let mut v2: *mut i64; // stack - 0xa0 | x21 | x22
  let mut v3: i64; // x20 | x24
  let mut v4: u64; // tmp
  let mut v5: *mut *const (); // pc
  let mut v6: [u8; 16]; // q1 | stack - 0xc0
  let mut v7: *mut i64; // stack - 0xa0 | x21 | x22 | x8
  let mut v8: u64; // stack - 0x98 | x0 | x11 | x21 | x23
  let mut v9: *mut i64; // x0 | x27
  let mut v10: u64; // x26 | x8
  let mut v11: u8; // b8 | d8 | h8 | s8 | w9
  let mut v12: *mut u64; // x9
  let mut v13: *mut u64; // x9
  let mut v14: u64; // x0 | x10 | x22 | x23
  let mut v15: u64; // d0 | stack - 0x98 | x11 | x19 | x21 | x23 | x27 | x8
  let mut v16: i64; // tmp_ldxn | x19 | x24 | x8
  let mut v17: i64; // stack - 0xc8 | x13 | x21
  let mut v18: i64; // x25
  let mut v19: *mut i64; // x26 | x27 | x8
  let mut v20: *mut i64; // x27
  let mut v21: i64; // d0 | tmp_ldxn | x8
  let mut v22: u64; // d9 | x0
  let mut v23: [u8; 16]; // q0 | stack - 0xb0
  let mut v24: u64; // stack - 0x98 | x11 | x21 | x23
  
  v17 = *((a0 as i64 + 0xe0) as *mut i64);
  if 0x7fffffffffffffff <= *((v17 + 0x10) as *mut u64) { // branch-flip
// label_102f32330:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10967fc00);
// label_102f3233c:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10967fc48);
// label_102f32348:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10967fc60);
  }
  else {
    *((v17 + 0x10) as *mut u64) = *((v17 + 0x10) as *mut u64) + 1;
    v8 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountNamespaceINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB2I_6future6future6Futurep6OutputuEL_EEEINtNtB2I_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBQ_(v17 + 0x18);
    *((v17 + 0x10) as *mut i64) = *((v17 + 0x10) as *mut i64) + -1;
    if v8 & 1 != 0 {
      return 1;
    }
    v17 = *((a0 as i64 + 0xf0) as *mut i64);
    if *((v17 + 0x10) as *mut u64) <= 0x7ffffffffffffffe {
      *((v17 + 0x10) as *mut u64) = *((v17 + 0x10) as *mut u64) + 1;
      if *((v17 + 0x30) as *mut i64) != 0 {
        v2 = *a1 as *mut i64;
        v8 = a1[1];
        v13 = &mut v2[2] as *mut u64;
        v15 = v8;
        if 8 <= v8 { // branch-flip
          v14 = 0;
          v12 = v13;
          loop {
            v13 = &mut v12[1];
            v14 = (*v12 ^ (v14 >> 0x3b | v14 << 5)) * 0x517cc1b727220a95;
            v15 -= 8;
            v12 = v13;
            if !(7 < v15) {
              break;
            }
          }
        }
        else {
          v14 = 0;
        }
        v12 = v13;
        if 4 <= v15 {
          v12 = (v13 as i64 + 4) as *mut u64;
          v14 = (*(v13 as *mut u32) as u64 ^ (v14 >> 0x3b | v14 << 5)) * 0x517cc1b727220a95;
          v15 -= 4;
        }
        while v15 != 0 {
          v13 = (v12 as i64 + 1) as *mut u64;
          v14 = (*(v12 as *mut u8) as u64 ^ (v14 >> 0x3b | v14 << 5)) * 0x517cc1b727220a95;
          v15 -= 1;
          v12 = v13;
        }
        v16 = 0;
        v10 = ((v14 >> 0x3b | v14 << 5) ^ 0xff) * 0x517cc1b727220a95;
        v3 = *((v17 + 0x18) as *mut i64);
        v14 = *((v17 + 0x20) as *mut u64);
        v11 = (v10 >> 0x39) as u8;
        v10 &= v14;
        v22 = *((v3 + v10) as *mut u64);
        v15 = CONCAT17(-(((v22 as u64) >> 0x38) as u8 == v11),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == v11),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == v11),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == v11),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == v11),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == v11),CONCAT11(-(((v22 as u64) >> 8) as u8 == v11),-(v22 as u8 == v11))))))));
        loop {
          v15 &= 0x8080808080808080;
          if v15 != 0 {
            loop {
              v4 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
              v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
              v1 = v3 + (v10 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v14) * -0x30;
              v19 = *((v1 + -0x30) as *mut *mut i64);
              if v2 != v19 && v8 == *((v1 + -0x28) as *mut u64) { // branch-flip
                if memcmp(&mut v2[2],&mut v19[2],v8) == 0 {
// label_102f32138:
                  v16 = *((v1 + -8) as *mut i64);
                  if v16 == 0 {
                    /* kuna: unstructured goto to label_102f322bc */ panic!("kuna: unstructured goto to label_102f322bc");
                  }
                  v18 = *((a0 as i64 + 0x110) as *mut i64);
                  v19 = *((v1 + -0x20) as *mut *mut i64);
                  v20 = &mut v19[1];
                  v21 = *v19;
                  v3 = *((a0 as i64 + 0xc0) as *mut i64);
                  v1 = *((a0 as i64 + 200) as *mut i64);
                  v15 = CONCAT17(-(0 <= v21),CONCAT16(-(b'\0' <= (((v21 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v21 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v21 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v21 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v21 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v21 as u64) >> 8) as u8)),-(b'\0' <= (v21 as u8))))))))) & 0x8080808080808080;
                  /* kuna: unstructured goto to label_102f3217c */ panic!("kuna: unstructured goto to label_102f3217c");
                }
              }
              else if v2 == v19 && v8 == *((v1 + -0x28) as *mut u64) {
                /* kuna: unstructured goto to label_102f32138 */ panic!("kuna: unstructured goto to label_102f32138");
              }
              v15 = v15 - 1 & v15;
              if !(v15 != 0) {
                break;
              }
            }
          }
          if NEON_umaxv(CONCAT17(-(((v22 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v22 as u64) >> 8) as u8 == 0xff),-(v22 as u8 == 0xff)))))))),1) & 1 != 0 {
            break;
          }
          v16 += 8;
          v10 = v10 + v16 & v14;
          v22 = *((v3 + v10) as *mut u64);
          v15 = CONCAT17(-(((v22 as u64) >> 0x38) as u8 == v11),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == v11),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == v11),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == v11),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == v11),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == v11),CONCAT11(-(((v22 as u64) >> 8) as u8 == v11),-(v22 as u8 == v11))))))));
        }
      }
      v22 = 1;
      /* kuna: unstructured goto to label_102f322f4 */ panic!("kuna: unstructured goto to label_102f322f4");
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10967fc18);
  v5 = SoftwareBreakpoint(1,0x102f32364) as *mut *const (); // jump-as-call, return-dupe
  return (*v5)();
  loop {
    if 0x7fffffffffffffff <= *((v18 + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_102f3233c */ panic!("kuna: unstructured goto to label_102f3233c");
    }
    *((v18 + 0x10) as *mut u64) = *((v18 + 0x10) as *mut u64) + 1;
    v14 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB2I_6future6future6Futurep6OutputuEL_EEEINtNtB2I_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBQ_(v18 + 0x18,v6);
    *((v18 + 0x10) as *mut i64) = *((v18 + 0x10) as *mut i64) + -1;
    if v14 & 1 != 0 {
      /* kuna: unstructured goto to label_102f322c8 */ panic!("kuna: unstructured goto to label_102f322c8");
    }
    v14 = *((v3 + 0x10) as *mut u64);
    if 0x7fffffffffffffff <= v14 {
      /* kuna: unstructured goto to label_102f32348 */ panic!("kuna: unstructured goto to label_102f32348");
    }
    *((v3 + 0x10) as *mut u64) = v14 + 1;
    v9 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_9MountSlotINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBQ_(v3 + 0x18,v6) as *mut i64;
    if (v9 != core::ptr::null_mut__ && ((*v9 != 1 || ((v9[2] as *mut i64 != 0xffffffffffffffff as *mut i64 && (*(v9[2] as *mut i64) != 0)))))) {
      *((v3 + 0x10) as *mut u64) = v14;
      /* kuna: unstructured goto to label_102f322c8 */ panic!("kuna: unstructured goto to label_102f322c8");
    }
    *((v3 + 0x10) as *mut u64) = v14;
    v21 = *v7;
    *v7 = v21 + -1;
    LORelease();
    if v21 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v7);
    }
    v15 = v15 - 1 & v15;
    v16 -= 1;
    if v16 == 0 {
      break;
    }
// label_102f3217c:
    while v15 == 0 {
      v9 = &mut v20[1];
      v21 = *v20;
      v19 = &mut v19[-0x20];
      v15 = CONCAT17(-(0 <= v21),CONCAT16(-(b'\0' <= (((v21 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v21 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v21 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v21 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v21 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v21 as u64) >> 8) as u8)),-(b'\0' <= (v21 as u8))))))))) & 0x8080808080808080;
      v20 = v9;
    }
    v21 = *v2;
    *v2 = v21 + 1;
    if v21 < 0 {
      v5 = SoftwareBreakpoint(1,0x102f32364) as *mut *const ();
      return (*v5)();
    }
    v14 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
    v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
    v14 = LZCOUNT(v14 >> 0x20 | v14 << 0x20) & 0x78;
    v6._0_16_ = *((v19 as i64 + v14 * -4 + -0x20) as *mut [u8; 16]);
    v23._0_16_ = *((v19 as i64 + v14 * -4 + -0x10) as *mut [u8; 16]);
    v7 = v2;
    v24 = v8;
    if 0x7fffffffffffffff <= *((v1 + 0x10) as *mut u64) {
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10967fc30);
      /* kuna: unstructured goto to label_102f32330 */ panic!("kuna: unstructured goto to label_102f32330");
    }
    *((v1 + 0x10) as *mut u64) = *((v1 + 0x10) as *mut u64) + 1;
    v14 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_12MountRequestINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBQ_(v1 + 0x18,v6);
    *((v1 + 0x10) as *mut i64) = *((v1 + 0x10) as *mut i64) + -1;
    if v14 & 1 != 0 {
// label_102f322c8:
      v16 = *v7;
      *v7 = v16 + -1;
      LORelease();
      if v16 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v7);
      }
      v22 = 1;
      /* kuna: unstructured goto to label_102f322f4 */ panic!("kuna: unstructured goto to label_102f322f4");
    }
  }
// label_102f322bc:
  v22 = 0;
// label_102f322f4:
  *((v17 + 0x10) as *mut i64) = *((v17 + 0x10) as *mut i64) + -1;
  return v22;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f32364; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore35mount_existing_checkout_with_intent
// Demangled: <worktree_mount::WorktreeMountStore>::mount_existing_checkout_with_intent
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore35mount_existing_checkout_with_intent(mut a0: *mut u64, mut a1: u64, mut a2: *mut u64, mut a3: u64, mut a4: u64, mut a5: *mut (), mut a6: u64, mut a7: *mut u64, mut a8: u8)
{
  let mut v1: u8; // stack + 0x0 | w25
  let mut v2: [u8; 312]; // stack - 0x198
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: *mut (); // x0 | x26
  let mut v5: *mut i64; // x22
  let mut v6: *mut i64; // x24
  let mut v7: u64; // q0 | x27
  let mut v8: *mut i64; // x28
  let mut v9: u64; // d1
  let mut v10: u64; // q1
  
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v2);
  v8 = a2[4] as *mut i64;
  v3 = *v8;
  *v8 = v3 + 1;
  if 0 <= v3 {
    v5 = a2[5] as *mut i64;
    v3 = *v5;
    *v5 = v3 + 1;
    if v3 != -1 {
      v6 = a2[6] as *mut i64;
      v3 = *v6;
      *v6 = v3 + 1;
      if 0 <= v3 {
        if 0 <= (a6 as i64) {
          /* kuna: unstructured goto to label_102f323f0 */ panic!("kuna: unstructured goto to label_102f323f0");
        }
        v7 = 0;
        loop {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v7,a6);
          a3 = v7;
// label_102f323f0:
          if a6 == 0 {
            break;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v7 = 1;
          v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1) as *mut ();
          if v4 != core::ptr::null_mut__ {
            memcpy(v4,a5,a6);
// label_102f32430:
            v1 = a8;
            memcpy(&mut a0[6],v2,0x130);
            a0[0x33] = a3;
            a0[0x34] = a4;
            v7 = a2[1];
            v9 = a2[2];
            v10 = a2[3];
            a0[0x2c] = *a2;
            a0[0x2d] = v7;
            a0[0x2e] = v9;
            a0[0x2f] = v10;
            a0[0x30] = v8 as u64;
            a0[0x31] = v5 as u64;
            a0[0x32] = v6 as u64;
            *(&mut a0[0xd3] as *mut u8) = v1;
            v7 = a7[1];
            *a0 = *a7;
            a0[1] = v7;
            a0[2] = a7[2];
            a0[3] = a6;
            a0[4] = v4 as u64;
            a0[5] = a6;
            *((a0 as i64 + 0x699) as *mut u8) = 0;
            return;
          }
        }
        v4 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_102f32430 */ panic!("kuna: unstructured goto to label_102f32430");
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x102f3249c) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f3249c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore36clear_synced_frontiers_for_namespace
// Demangled: <worktree_mount::WorktreeMountStore>::clear_synced_frontiers_for_namespace
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore36clear_synced_frontiers_for_namespace(mut a0: *mut i64, mut a1: *mut (), mut a2: *mut i64)
{
  let mut v1: *mut i64; // x12
  let mut v2: *mut i64; // x11
  let mut v3: i64; // tmp_ldxn | x10 | x13
  let mut v4: *mut i64; // x9
  let mut v5: i64; // x10
  
  v4 = *a2 as *mut i64;
  v3 = *v4;
  *v4 = v3 + 1;
  if 0 <= v3 {
    v5 = a2[1];
    v1 = *((a1 as i64 + 0x68) as *mut *mut i64);
    v2 = *((a1 as i64 + 0x70) as *mut *mut i64);
    v3 = *v1;
    *v1 = v3 + 1;
    if (0 <= v3 && ((v2 == core::ptr::null_mut__ || (v3 = *v2, *v2 = v3 + 1, 0 <= v3)))) {
      a0[3] = v5;
      a0[4] = v1 as i64;
      *a0 = v2 as i64;
      a0[1] = -1;
      a0[2] = v4 as i64;
      *((a0 as i64 + 0x29) as *mut u8) = 0;
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x102f324ec) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f324ec; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore39preferred_mount_location_for_repository
// Demangled: <worktree_mount::WorktreeMountStore>::preferred_mount_location_for_repository
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore39preferred_mount_location_for_repository(mut a0: *mut (), mut a1: u64, mut a2: *mut u64)
{
  let mut v1: u64; // q0
  
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1);
  v1 = a2[1];
  *((a0 as i64 + 0x130) as *mut u64) = *a2;
  *((a0 as i64 + 0x138) as *mut u64) = v1;
  *((a0 as i64 + 0x140) as *mut u8) = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f32524; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore3new
// Demangled: <worktree_mount::WorktreeMountStore>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore3new(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x117 | stack - 0x118 | stack - 0x120 | stack - 0x140
  let mut v2: *mut i64; // stack - 0x128 | stack - 0x1c8 | x10 | x26 | x27
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: *mut [u8; 16]; // stack - 0x1d8 | x0 | x24 | x8
  let mut v5: u64; // q0 | x0 | x20
  let mut v6: *mut [u8; 16]; // stack - 0x198 | x0 | x21 | x9
  let mut v7: *mut [u8; 16]; // x0 | x25
  let mut v8: *mut [u8; 16]; // stack - 0x178 | x0 | x9
  let mut v9: *mut [u8; 16]; // stack - 0x190 | x0 | x11 | x20
  let mut v10: *mut [u8; 16]; // stack - 0x180 | x0 | x8
  let mut v11: *mut u64; // stack - 0x1b8 | x0 | x20 | x9
  let mut v12: *mut u64; // stack - 0x188 | x0 | x10
  let mut v13: *mut u64; // stack - 0x1a0 | x0 | x8
  let mut v14: *mut u64; // x0 | x21
  let mut v15: *mut u64; // x0 | x26
  let mut v16: *mut u64; // x0 | x23
  let mut v17: *mut u64; // x0 | x20
  let mut v18: *mut u64; // x0 | x28
  let mut v19: *mut [u8; 16]; // x0 | x27
  let mut v20: *mut u64; // x0 | x22
  let mut v21: *mut u64; // x0 | x24
  let mut v22: *mut u64; // x0
  let mut v23: *mut i64; // stack - 0x128 | stack - 0x1a8 | x26 | x8
  let mut v24: *mut i64; // stack - 0x128 | stack - 0x1c8 | x10 | x27
  let mut v25: [u8; 16]; // d0 | q0 | x1:x0
  let mut v26: [u8; 16]; // d0 | q0 | q1 | ram 0x10967f1f8 | stack - 0x150
  let mut v27: [u8; 16]; // d0 | q0 | q1 | ram 0x10967f208 | stack - 0x160
  let mut v28: [u8; 16]; // d0 | q0
  let mut v29: [u8; 16]; // d0 | q0
  let mut v30: [u8; 16]; // d0 | q0
  let mut v31: [u8; 16]; // d0 | q0
  let mut v32: [u8; 16]; // d0 | q0
  let mut v33: [u8; 16]; // q0 | stack - 0x170
  let mut v34: u64; // d1
  let mut v35: u64; // q1
  let mut v36: u64; // d2
  let mut v37: u64; // q2
  let mut v38: u64; // d0 | stack - 0x170
  let mut v39: u64; // q0 | stack - 0x168
  let mut v40: u64; // d0 | stack - 0x160
  let mut v41: u64; // q0 | stack - 0x158
  let mut v42: u64; // d1 | stack - 0x150
  let mut v43: u64; // q1 | stack - 0x148
  let mut v44: u64; // stack - 0x120 | x0
  let mut v45: u8; // stack - 0x118
  let mut v46: [u8; 7]; // stack - 0x117
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut [u8; 16];
  if v4 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_102f32ab0 */ panic!("kuna: unstructured goto to label_102f32ab0");
  }
  *(v4[1] as *mut u64) = 0;
  v4[1][8] = 0;
  *(v4[2] as *mut u64) = 0;
  *(&mut v4[2][8] as *mut u64) = 8;
  *(v4[3] as *mut u64) = 0;
  v25._8_8_ = 1;
  v25._0_8_ = 1;
  *v4 = v25._0_16_;
  v5 = __RNvMsd_Cs22YO9kUvf1T_14worktree_mountNtB5_11MountEvents9subscribe();
  v24 = *a1 as *mut i64;
  v3 = *v24;
  *v24 = v3 + 1;
  if (v3 < 0 || (v3 = *v24, *v24 = v3 + 1, v3 < 0)) {
    (*(SoftwareBreakpoint(1,0x102f32afc) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v44 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage11storage_now(&mut v24[2]);
  v45 = 0;
  v2 = v24;
  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMs3_Cs22YO9kUvf1T_14worktree_mountNtB1a_18MountRecordStorage3new0EB1a_(v1,&mut a1[1],&mut v2,0x10967f9f0);
  v25._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEE3newCs22YO9kUvf1T_14worktree_mount(v1);
  v3 = *(v24[0x60] as *mut i64);
  *(v24[0x60] as *mut i64) = v3 + 1;
  if v3 < 0 {
    (*(SoftwareBreakpoint(1,0x102f32afc) as *mut *const ()))();
    return;
  }
  v33 = *(&mut v24[0x60] as *mut [u8; 16]);
  if v24[0xbc] == -1 {
    /* kuna: unstructured goto to label_102f32648 */ panic!("kuna: unstructured goto to label_102f32648");
  }
  if v24[0xbf] == -1 {
    /* kuna: unstructured goto to label_102f32648 */ panic!("kuna: unstructured goto to label_102f32648");
  }
  __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(&mut v2,v24[0xc0],v24[0xc1]);
  v23 = v2;
  v1[8] = v45;
  v1._0_8_ = v44;
  v1._9_7_ = v46;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
  while v6 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_102f32648:
    v23 = 0xffffffffffffffff as *mut i64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
  }
  v26._8_8_ = 1;
  v26._0_8_ = 1;
  *v6 = v26._0_16_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8) as *mut [u8; 16];
  if v7 != core::ptr::null_mut__ { // branch-flip
    *(v7[1] as *mut u64) = 0;
    *(&mut v7[1][8] as *mut u64) = 0;
    v7[2][0] = 0;
    *(&mut v7[2][8] as *mut u64) = 0;
    *(v7[3] as *mut u64) = 8;
    *(v7[4] as *mut u64) = 0;
    *(&mut v7[4][8] as *mut u64) = 0;
    *(&mut v7[3][8] as *mut u64) = 0;
    v27._8_8_ = 1;
    v27._0_8_ = 1;
    *v7 = v27._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
    if v8 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102f32ad4 */ panic!("kuna: unstructured goto to label_102f32ad4");
    }
    v28._8_8_ = 1;
    v28._0_8_ = 1;
    *v8 = v28._0_16_;
    v8[1] = dat_106fe7050;
    *(v8[2] as *mut u64) = v5;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
    if v9 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102f32ae0 */ panic!("kuna: unstructured goto to label_102f32ae0");
    }
    v29._8_8_ = 1;
    v29._0_8_ = 1;
    *v9 = v29._0_16_;
    *(v9[1] as *mut u64) = 0;
    *(&mut v9[1][8] as *mut u64) = 0;
    *(v9[3] as *mut u64) = 0;
    *(&mut v9[3][8] as *mut u64) = 0;
    *(&mut v9[2][8] as *mut u64) = 0;
    v9[4][0] = 0;
    v3 = *(*v9 as *mut i64);
    *(*v9 as *mut i64) = v3 + 1;
    if v3 < 0 {
      (*(SoftwareBreakpoint(1,0x102f32afc) as *mut *const ()))();
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
    if v10 == core::ptr::null_mut__ {
// label_102f32abc:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
      /* kuna: unstructured goto to label_102f32ac8 */ panic!("kuna: unstructured goto to label_102f32ac8");
    }
    v30._8_8_ = 1;
    v30._0_8_ = 1;
    *v10 = v30._0_16_;
    *(v10[1] as *mut u64) = 0;
    *(&mut v10[1][8] as *mut *mut [u8; 16]) = v9;
    *(v10[2] as *mut *mut [u8; 16]) = v9;
    *(&mut v10[2][8] as *mut u64) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
    if v11 == core::ptr::null_mut__ {
// label_102f32ab0:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
      /* kuna: unstructured goto to label_102f32abc */ panic!("kuna: unstructured goto to label_102f32abc");
    }
    *v11 = 1;
    v11[1] = 1;
    v11[2] = 0;
    v27._0_16_ = dat_10967f208;
    v26._0_16_ = dat_10967f1f8;
    *(&mut v11[3] as *mut [u8; 16]) = dat_10967f1f8;
    *(&mut v11[5] as *mut [u8; 16]) = v27._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
    if v12 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102f32ab0 */ panic!("kuna: unstructured goto to label_102f32ab0");
    }
    *v12 = 1;
    v12[1] = 1;
    v12[2] = 0;
    *(&mut v12[3] as *mut [u8; 16]) = v26._0_16_;
    *(&mut v12[5] as *mut [u8; 16]) = v27._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
    if v9 != core::ptr::null_mut__ {
      v31._8_8_ = 1;
      v31._0_8_ = 1;
      *v9 = v31._0_16_;
      *(v9[1] as *mut u64) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
      if v13 != core::ptr::null_mut__ {
        *v13 = 1;
        v13[1] = 1;
        v13[2] = 0;
        *(&mut v13[3] as *mut [u8; 16]) = v26._0_16_;
        *(&mut v13[5] as *mut [u8; 16]) = v27._0_16_;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
        if v14 != core::ptr::null_mut__ {
          *v14 = 1;
          v14[1] = 1;
          v14[2] = 0;
          *(&mut v14[3] as *mut [u8; 16]) = v26._0_16_;
          *(&mut v14[5] as *mut [u8; 16]) = v27._0_16_;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
          if v15 != core::ptr::null_mut__ {
            *v15 = 1;
            v15[1] = 1;
            v15[2] = 0;
            *(&mut v15[3] as *mut [u8; 16]) = v26._0_16_;
            *(&mut v15[5] as *mut [u8; 16]) = v27._0_16_;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
            if v16 != core::ptr::null_mut__ {
              *v16 = 1;
              v16[1] = 1;
              v16[2] = 0;
              *(&mut v16[3] as *mut [u8; 16]) = v26._0_16_;
              *(&mut v16[5] as *mut [u8; 16]) = v27._0_16_;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
              if v17 != core::ptr::null_mut__ {
                *v17 = 1;
                v17[1] = 1;
                v17[2] = 0;
                *(&mut v17[3] as *mut [u8; 16]) = v26._0_16_;
                *(&mut v17[5] as *mut [u8; 16]) = v27._0_16_;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
                if v18 != core::ptr::null_mut__ {
                  *v18 = 1;
                  v18[1] = 1;
                  v18[2] = 0;
                  *(&mut v18[3] as *mut [u8; 16]) = v26._0_16_;
                  *(&mut v18[5] as *mut [u8; 16]) = v27._0_16_;
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
                  if v19 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_102f32abc */ panic!("kuna: unstructured goto to label_102f32abc");
                  }
                  *(v19[1] as *mut u64) = 0;
                  *(&mut v19[1][8] as *mut u64) = 0;
                  v32._8_8_ = 1;
                  v32._0_8_ = 1;
                  *v19 = v32._0_16_;
                  *(v19[2] as *mut u64) = 8;
                  *(&mut v19[2][8] as *mut u64) = 0;
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
                  if v20 != core::ptr::null_mut__ {
                    *v20 = 1;
                    v20[1] = 1;
                    v20[2] = 0;
                    *(&mut v20[3] as *mut [u8; 16]) = v26._0_16_;
                    *(&mut v20[5] as *mut [u8; 16]) = v27._0_16_;
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
                    if v21 != core::ptr::null_mut__ {
                      *v21 = 1;
                      v21[1] = 1;
                      v21[2] = 0;
                      *(&mut v21[3] as *mut [u8; 16]) = v26._0_16_;
                      *(&mut v21[5] as *mut [u8; 16]) = v27._0_16_;
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
                      if v22 != core::ptr::null_mut__ {
                        *v22 = 1;
                        v22[1] = 1;
                        v22[2] = 0;
                        v40 = SUB168(v27._0_16_,0);
                        v41 = SUB168(v27._0_16_,8);
                        v42 = SUB168(v26._0_16_,0);
                        v43 = SUB168(v26._0_16_,8);
                        v22[3] = v42;
                        v22[4] = v43;
                        v22[5] = v40;
                        v22[6] = v41;
                        v34 = *a1;
                        v35 = a1[1];
                        v5 = a1[3];
                        a0[5] = a1[2];
                        a0[6] = v5;
                        v5 = a1[5];
                        v36 = a1[6];
                        v37 = a1[7];
                        a0[7] = a1[4];
                        a0[8] = v5;
                        a0[9] = v36;
                        a0[10] = v37;
                        v5 = a1[9];
                        a0[0xb] = a1[8];
                        a0[0xc] = v5;
                        a0[3] = v34;
                        a0[4] = v35;
                        a0[0xd] = v24 as u64;
                        a0[0xe] = SUB168(v25._0_16_,0);
                        a0[0xf] = SUB168(v25._0_16_,8);
                        v38 = SUB168(v33,0);
                        v39 = SUB168(v33,8);
                        a0[0x10] = v38;
                        a0[0x11] = v39;
                        *(&mut a0[0x25] as *mut u16) = 0;
                        *a0 = v23 as u64;
                        a0[1] = v1._0_8_;
                        a0[2] = v1._8_8_;
                        a0[0x12] = v6 as u64;
                        a0[0x13] = 0x10967fc78;
                        a0[0x14] = v7 as u64;
                        a0[0x15] = v4 as u64;
                        a0[0x16] = v8 as u64;
                        a0[0x17] = v10 as u64;
                        a0[0x18] = v11 as u64;
                        a0[0x19] = v12 as u64;
                        a0[0x1a] = v9 as u64;
                        a0[0x1b] = v13 as u64;
                        a0[0x1c] = v14 as u64;
                        a0[0x1d] = v15 as u64;
                        a0[0x1e] = v16 as u64;
                        a0[0x1f] = v17 as u64;
                        a0[0x20] = v18 as u64;
                        a0[0x21] = v19 as u64;
                        a0[0x22] = v20 as u64;
                        a0[0x23] = v21 as u64;
                        a0[0x24] = v22 as u64;
                        return;
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
      /* kuna: unstructured goto to label_102f32ab0 */ panic!("kuna: unstructured goto to label_102f32ab0");
    }
  }
  else {
// label_102f32ac8:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
// label_102f32ad4:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
// label_102f32ae0:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  (*(SoftwareBreakpoint(1,0x102f32afc) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f32afc; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore42set_session_repository_location_preference
// Demangled: <worktree_mount::WorktreeMountStore>::set_session_repository_location_preference
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore42set_session_repository_location_preference(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: *mut i64)
{
  let mut v1: *mut i64; // x13
  let mut v2: i64; // stack - 0x68 | x22 | x9
  let mut v3: [u8; 16]; // q0 | stack - 0x50
  let mut v4: i64; // x20 | x9
  let mut v5: i64; // x21
  let mut v6: i64; // x23
  let mut v7: *mut [u8; 16]; // stack - 0x60 | x19 | x24 | x8
  let mut v8: *mut [u8; 16]; // x24
  let mut v9: *mut [u8; 16]; // stack - 0x60 | x19 | x24 | x8
  let mut v10: i64; // stack - 0x58 | x22 | x8
  
  v5 = *a2;
  v3._0_16_ = *a1;
  __RNvMs4_NtCs3D23YHuNlAj_7deltadb16repository_storeNtB5_15RepositoryStore26same_remote_repository_ids(&mut v2,*((*((a0 as i64 + 0x18) as *mut i64) + 0x550) as *mut i64) + 0x10,v3);
  v4 = 0;
  loop {
    if v10 * 0x10 - v4 == 0 {
      if v10 == v2 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdE8grow_oneCs22YO9kUvf1T_14worktree_mount(&mut v2);
      }
      v9[v10] = *a1;
      v10 += 1;
      break;
    }
    v1 = &mut (*v9)[v4] as *mut i64;
    v4 += 0x10;
    if !(v1[1] != *((*a1 as i64 + 8) as *mut i64) || *v1 != *(*a1 as *mut i64)) {
      break;
    }
  }
  v4 = *((a0 as i64 + 0x118) as *mut i64);
  if *((v4 + 0x10) as *mut i64) == 0 {
    *((v4 + 0x10) as *mut u64) = 0xffffffffffffffff;
    if v10 != 0 {
      v6 = v10 << 4;
      v7 = v9;
      loop {
        v8 = &mut v7[1];
        v3._0_16_ = *v7;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdbINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs22YO9kUvf1T_14worktree_mount(v4 + 0x18,v3,v5 != -1);
        v6 -= 0x10;
        v7 = v8;
        if !(v6 != 0) {
          break;
        }
      }
    }
    if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v2 << 4,1);
    }
    *((v4 + 0x10) as *mut i64) = *((v4 + 0x10) as *mut i64) + 1;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10967fca8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f32c2c; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore43mount_existing_checkout_preserving_identity
// Demangled: <worktree_mount::WorktreeMountStore>::mount_existing_checkout_preserving_identity
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore43mount_existing_checkout_preserving_identity(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: u64)
{
  __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore35mount_existing_checkout_with_intent(a0,a1,a2,a3,a4,a5,a6,a7,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f32c70; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore44detach_existing_checkout_preserving_contents
// Demangled: <worktree_mount::WorktreeMountStore>::detach_existing_checkout_preserving_contents
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore44detach_existing_checkout_preserving_contents(mut a0: *mut u64, mut a1: u64, mut a2: *mut u64, mut a3: u64, mut a4: u64, mut a5: *mut (), mut a6: u64, mut a7: *mut u64)
{
  let mut v1: [u8; 312]; // stack - 0x198
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut (); // x0 | x26
  let mut v4: *mut i64; // x22
  let mut v5: *mut i64; // x24
  let mut v6: u64; // q0 | x27
  let mut v7: *mut i64; // x28
  let mut v8: u64; // d1
  let mut v9: u64; // q1
  
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,a1);
  v7 = a2[4] as *mut i64;
  v2 = *v7;
  *v7 = v2 + 1;
  if 0 <= v2 {
    v4 = a2[5] as *mut i64;
    v2 = *v4;
    *v4 = v2 + 1;
    if v2 != -1 {
      v5 = a2[6] as *mut i64;
      v2 = *v5;
      *v5 = v2 + 1;
      if 0 <= v2 {
        if 0 <= (a6 as i64) {
          /* kuna: unstructured goto to label_102f32d00 */ panic!("kuna: unstructured goto to label_102f32d00");
        }
        v6 = 0;
        loop {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v6,a6);
          a3 = v6;
// label_102f32d00:
          if a6 == 0 {
            break;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v6 = 1;
          v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1) as *mut ();
          if v3 != core::ptr::null_mut__ {
            memcpy(v3,a5,a6);
// label_102f32d40:
            a0[0x33] = a3;
            a0[0x34] = a4;
            v6 = a2[1];
            v8 = a2[2];
            v9 = a2[3];
            a0[0x2c] = *a2;
            a0[0x2d] = v6;
            a0[0x2e] = v8;
            a0[0x2f] = v9;
            a0[0x30] = v7 as u64;
            a0[0x31] = v4 as u64;
            a0[0x32] = v5 as u64;
            memcpy(&mut a0[6],v1,0x130);
            v6 = a7[1];
            *a0 = *a7;
            a0[1] = v6;
            a0[2] = a7[2];
            a0[3] = a6;
            a0[4] = v3 as u64;
            a0[5] = a6;
            *(&mut a0[0xca] as *mut u8) = 0;
            return;
          }
        }
        v3 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_102f32d40 */ panic!("kuna: unstructured goto to label_102f32d40");
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x102f32da4) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f32da4; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore46reattach_existing_checkout_preserving_contents
// Demangled: <worktree_mount::WorktreeMountStore>::reattach_existing_checkout_preserving_contents
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore46reattach_existing_checkout_preserving_contents(mut a0: *mut u64, mut a1: u64, mut a2: *mut u64, mut a3: *mut u64, mut a4: u64, mut a5: u64, mut a6: *mut u64)
{
  let mut v1: [u8; 304]; // stack - 0x180
  let mut v2: i64; // tmp_ldxn | x10 | x11 | x12 | x13 | x14 | x9
  let mut v3: *mut i64; // x8
  let mut v4: *mut i64; // x9
  let mut v5: *mut i64; // x10
  let mut v6: *mut i64; // x11
  let mut v7: *mut i64; // x12
  let mut v8: *mut i64; // x13
  let mut v9: u64; // q0
  let mut v10: u64; // d1
  let mut v11: u64; // q1
  
  __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,a1);
  v3 = a2[4] as *mut i64;
  v2 = *v3;
  *v3 = v2 + 1;
  if 0 <= v2 {
    v4 = a2[5] as *mut i64;
    v2 = *v4;
    *v4 = v2 + 1;
    if v2 != -1 {
      v5 = a2[6] as *mut i64;
      v2 = *v5;
      *v5 = v2 + 1;
      if 0 <= v2 {
        v6 = a3[4] as *mut i64;
        v2 = *v6;
        *v6 = v2 + 1;
        if 0 <= v2 {
          v7 = a3[5] as *mut i64;
          v2 = *v7;
          *v7 = v2 + 1;
          if v2 != -1 {
            v8 = a3[6] as *mut i64;
            v2 = *v8;
            *v8 = v2 + 1;
            if 0 <= v2 {
              v9 = a2[1];
              v10 = a2[2];
              v11 = a2[3];
              a0[0x29] = *a2;
              a0[0x2a] = v9;
              a0[0x2b] = v10;
              a0[0x2c] = v11;
              a0[0x2d] = v3 as u64;
              a0[0x2e] = v4 as u64;
              a0[0x2f] = v5 as u64;
              v9 = a3[1];
              v10 = a3[2];
              v11 = a3[3];
              a0[0x30] = *a3;
              a0[0x31] = v9;
              a0[0x32] = v10;
              a0[0x33] = v11;
              a0[0x34] = v6 as u64;
              a0[0x35] = v7 as u64;
              a0[0x36] = v8 as u64;
              a0[0x37] = a4;
              a0[0x38] = a5;
              memcpy(&mut a0[3],v1,0x130);
              v9 = a6[1];
              *a0 = *a6;
              a0[1] = v9;
              a0[2] = a6[2];
              *(&mut a0[0xeb] as *mut u8) = 0;
              return;
            }
          }
        }
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x102f32eb8) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f32eb8; symbol: __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore5mount
// Demangled: <worktree_mount::WorktreeMountStore>::mount
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore5mount(mut a0: *mut u64, mut a1: u64, mut a2: *mut u64, mut a3: u64, mut a4: u64, mut a5: *mut (), mut a6: u64)
{
  let mut v1: [u8; 312]; // stack - 0x198
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut (); // x0 | x25
  let mut v4: *mut i64; // x21
  let mut v5: u64; // q0 | x26
  let mut v6: *mut i64; // x27
  let mut v7: *mut i64; // x28
  let mut v8: u64; // d1
  let mut v9: u64; // q1
  
  v6 = a2[4] as *mut i64;
  v2 = *v6;
  *v6 = v2 + 1;
  if 0 <= v2 {
    v7 = a2[5] as *mut i64;
    v2 = *v7;
    *v7 = v2 + 1;
    if v2 != -1 {
      v4 = a2[6] as *mut i64;
      v2 = *v4;
      *v4 = v2 + 1;
      if 0 <= v2 {
        __RNvXs1u_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStoreNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,a1);
        if 0 <= (a6 as i64) {
          /* kuna: unstructured goto to label_102f32f44 */ panic!("kuna: unstructured goto to label_102f32f44");
        }
        v5 = 0;
        loop {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v5,a6);
          a3 = v5;
// label_102f32f44:
          if a6 == 0 {
            break;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v5 = 1;
          v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1) as *mut ();
          if v3 != core::ptr::null_mut__ {
            memcpy(v3,a5,a6);
// label_102f32f80:
            memcpy(&mut a0[3],v1,0x130);
            a0[0x30] = a3;
            a0[0x31] = a4;
            v5 = a2[1];
            v8 = a2[2];
            v9 = a2[3];
            a0[0x29] = *a2;
            a0[0x2a] = v5;
            a0[0x2b] = v8;
            a0[0x2c] = v9;
            a0[0x2d] = v6 as u64;
            a0[0x2e] = v7 as u64;
            a0[0x2f] = v4 as u64;
            *a0 = a6;
            a0[1] = v3 as u64;
            a0[2] = a6;
            *(&mut a0[0xab] as *mut u8) = 0;
            return;
          }
        }
        v3 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_102f32f80 */ panic!("kuna: unstructured goto to label_102f32f80");
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x102f32fd8) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f68c44; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount15directory_mount13paths_overlap
// Demangled: worktree_mount::directory_mount::paths_overlap
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount15directory_mount13paths_overlap(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64) -> u64
{
  if __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath11starts_with(a0,a1,a2,a3) & 1 != 0 {
    return 1;
  }
  return __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath11starts_with(a2,a3,a0,a1); // tail-call
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f68ca0; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount15directory_mount16mount_is_healthy
// Demangled: worktree_mount::directory_mount::mount_is_healthy
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount15directory_mount16mount_is_healthy(mut a0: *mut (), mut a1: u64, mut a2: u64) -> u64 // early-return
{
  let mut v1: *mut u64; // x8
  let mut v2: *mut i64; // stack - 0x30 | x20
  let mut v3: *mut *const (); // pc
  let mut v4: *mut i64; // stack - 0x30 | x20 | x8
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: u64; // tmp_ldxn | x11 | x8 | x9
  let mut v7: u64; // x8
  let mut v8: i64; // stack - 0x28 | x8
  
  if __RNvMsk_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeMount10is_stopped() & 1 != 0 {
    return 0;
  }
  v5 = **((a0 as i64 + 0xc0) as *mut *mut i64);
  **((a0 as i64 + 0xc0) as *mut *mut i64) = v5 + 1;
  if v5 < 0 {
    v3 = SoftwareBreakpoint(1,0x102f68dbc) as *mut *const (); // jump-as-call
    return (*v3)();
  }
  v2 = *((a0 as i64 + 0xc0) as *mut *mut i64);
  v8 = *((a0 as i64 + 200) as *mut u64);
  v6 = v2[2];
  v4 = v2;
  if v6 <= 0xffffffffffffffef && v6 & 8 == 0 {
    if v2[2] == v6 {
      v2[2] = v6 + 0x10;
      /* kuna: unstructured goto to label_102f68d28 */ panic!("kuna: unstructured goto to label_102f68d28");
    }
  }
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&mut v2[2],0,a2,0xffffffff);
// label_102f68d28:
  v8 = v2[0x10];
  v7 = v2[3];
  v1 = &mut v2[2] as *mut u64;
  v6 = *v1;
  *v1 = v6 - 0x10;
  LORelease();
  if v6 & 0xfffffffffffffff2 != 0x12 { // branch-flip
    v5 = *v4;
    *v4 = v5 + -1;
    LORelease();
  }
  else {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v1);
    v5 = *v4;
    *v4 = v5 + -1;
    LORelease();
  }
  if v5 != 1 {
    return (0xf < v7) as u64;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StateNtNtCs3D23YHuNlAj_7deltadb8worktree11MountStatusEEE9drop_slowB2K_(&mut v4);
  return (0xf < v7) as u64;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f68dbc; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount15directory_mount19directory_mount_key
// Demangled: worktree_mount::directory_mount::directory_mount_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount15directory_mount19directory_mount_key(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16], mut a2: u64, mut a3: u64)
{
  let mut v1: *mut u64; // x0 | x22 | x25
  let mut v2: i64; // stack - 0xd8 | x1
  let mut v3: [u8; 16]; // q0 | stack - 0xb8 | stack - 0xc0 | x11 | x8
  let mut v4: *mut u64; // x0 | x22 | x25
  let mut v5: i64; // x1 | x24
  let mut v6: i64; // x26
  let mut v7: [u8; 16]; // q1 | x1:x0
  let mut v8: *mut (); // stack - 0xd0 | x23
  let mut v9: u64; // stack - 0xc8 | x20
  let mut v10: [u8; 16]; // q1 | stack - 0xb0
  let mut v11: *mut [u8; 16]; // stack - 0xa0 | x10
  let mut v12: i64; // d0 | ram 0x1096816d0 | stack - 0x98 | x8
  let mut v13: i64; // d0 | q0 | ram 0x1096816d8 | stack - 0x90 | x10
  let mut v14: u64; // d1 | q0 | ram 0x1096816e0 | stack - 0x88
  let mut v15: u64; // q1 | ram 0x1096816e8 | stack - 0x80 | x1
  let mut v16: u64; // stack - 0x78 | x2 | x9
  let mut v17: u64; // stack - 0x70
  
  v6 = *(&mut a1[2][8] as *mut i64);
  if *((v6 + 0x10) as *mut u64) <= 0x7ffffffffffffffe {
    v13 = *((v6 + 0x460) as *mut u64);
    v14 = *((v6 + 0x468) as *mut u64);
    v3._0_16_ = *((v6 + 0xa8) as *mut [u8; 16]);
    v10._0_16_ = *((v6 + 0xb8) as *mut [u8; 16]);
    v11 = 0x107e6b7da as *mut [u8; 16];
    v12 = 0xf;
    v15 = a2;
    v16 = a3;
    __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forTReNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdNtNtBX_5delta10TimelineIdRNtNtCsbDOmPPY3Dh7_4path8abs_path7AbsPathEEB2_(&mut v2,v3);
    v7 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v9);
    v5 = SUB168(v7,8);
    v4 = SUB168(v7,0);
    v1 = v4;
    if v5 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,v4) as *mut u64;
    }
    if v1 != core::ptr::null_mut__ {
      *v1 = 1;
      v1[1] = 1;
      memcpy(&mut v1[2],v8,v9);
      if v2 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v2,1);
      }
      if *((v6 + 0x10) as *mut i64) == 0 {
        *((v6 + 0x10) as *mut u64) = 0xffffffffffffffff;
        v16 = *((v6 + 0x58) as *mut u64);
        v11 = &mut a1[3];
        v3._8_8_ = v6 + 0x18;
        v3._0_8_ = *(*v11 as *mut i64) + 0x10;
        v10._8_8_ = &mut a1[2][8] as u64;
        v10._0_8_ = &mut a1[2] as u64;
        v12 = dat_1096816d0;
        v13 = dat_1096816d8;
        v14 = dat_1096816e0;
        v15 = dat_1096816e8;
        v17 = 0;
        v7 = a1[1];
        *a0 = *a1;
        a0[1] = v7;
        __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(v3);
        if ((v12 != 0 && (v13 != 0)) && (v5 = v13 * 0x21 + 0x29, v5 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12 + v13 * -0x20 + -0x20,v5,8);
        }
        *((v6 + 0x10) as *mut i64) = *((v6 + 0x10) as *mut i64) + 1;
        *(a0[2] as *mut *mut u64) = v1;
        *(&mut a0[2][8] as *mut u64) = v9;
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1096816f0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v4,v5);
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109681c30);
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1096816f0);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f729a4; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage11storage_now
// Demangled: worktree_mount::worktree_storage::storage_now
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage11storage_now(mut a0: *mut ()) -> i64
{
  let mut v1: i32; // w20
  let mut v2: u32; // stack - 0x5c | w21
  let mut v3: *mut i64; // stack - 0x50 | x0 | x19
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: *mut i64; // stack - 0x50 | x0 | x19
  let mut v6: i32; // w23 | w8
  let mut v7: i32; // w23
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: u32; // stack - 0x58 | w24
  let mut v10: u32; // stack - 0x54 | w22
  let mut v11: i64; // stack - 0x48 | x1
  
  v8 = (**((*((a0 as i64 + 0x2d8) as *mut i64) + 0x48) as *mut *mut *const ()))(*((a0 as i64 + 0x2d0) as *mut i64) + (*((*((a0 as i64 + 0x2d8) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
  v11 = SUB168(v8,8);
  v5 = SUB168(v8,0);
  v3 = v5;
  (**((v11 + 0x18) as *mut *mut *const ()))(&mut v2,v5 as i64 + (*((v11 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
  v6 = (v2 as i32) >> 0xd;
  v1 = v6 + -1;
  if 1 <= v6 { // branch-flip
    v7 = 0;
    v6 = 0;
    v4 = *v5;
    *v5 = v4 + -1;
    LORelease();
  }
  else {
    v6 = (1 - v6) as u32 / 400 + 1;
    v1 += v6 * 400;
    v6 *= -0x23ab1;
    v4 = *v5;
    *v5 = v4 + -1;
    LORelease();
    v7 = v6;
  }
  if v4 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v3);
    v6 = v7;
  }
  return (v9 as u64 + (((((v2 >> 4 & 0x1ff) + v6) - v1 / 100) + (v1 * 0x5b5 >> 2) + (v1 / 100 >> 2) + -0xaf93b) as i32) as i64 * 0x15180) * 1000 + v10 as u64 / 1000000;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f72af8; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists
// Demangled: worktree_mount::worktree_storage::table_exists
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(mut a0: *mut u8, mut a1: u64, mut a2: *mut *const (), mut a3: u64, mut a4: u64) // return-dupe x3
{
  let mut v1: i64; // stack - 0x78 | stack - 0xa0 | x8 | x9
  let mut v2: u64; // stack - 0x50 | x8
  let mut v3: i64; // stack - 0x78 | x9
  let mut v4: *mut i64; // stack - 0x88 | x9
  let mut v5: [*mut i64; 2]; // stack - 0x40 | x8
  let mut v6: bool; // tmpzr | w8 | zr
  let mut v7: i64; // x8 | x9
  let mut v8: u64; // stack - 0x70 | stack - 0x98 | x8
  let mut v9: [u8; 8]; // q0 | stack - 0x68 | stack - 0x90 | x8
  let mut v10: u64; // stack - 0x58 | stack - 0x80 | x10
  let mut v11: u64; // stack - 0x70 | x8
  let mut v12: [u8; 16]; // q0 | stack - 0x68 | stack - 0x90
  let mut v13: u64; // stack - 0x58 | x10
  let mut v14: i64; // stack - 0x48 | x1
  
  __RNvXse_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_8SqlValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(&mut v2,a3,a4);
  (*a2)(&mut v3,a1,0x107e6b997 as *mut u8,0x40,&mut v2,1);
  if v3 != -1 { // branch-flip
    v9._0_16_ = v12._0_16_;
    v10 = v13;
    v1 = v3;
    v8 = v11;
    v9._0_8_ = SUB168(v12._0_16_,0);
    v4 = SUB168(v12._0_16_,8);
    v6 = v9._0_8_ != 0;
    a0[1] = v6;
    *a0 = 0;
    v7 = *v4;
    *v4 = v7 + -1;
    if v7 + -1 == 0 {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v4);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v1);
    if v1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v1 * 0x28,8);
    }
  }
  else {
    *(&mut a0[8] as *mut u64) = v11;
    *a0 = 1;
  }
  if v2 <= 2 {
    return;
  }
  if v2 != 3 { // branch-flip
    if v14 == -1 {
      v7 = *v5[0];
      *v5[0] = v7 + -1;
      if v7 + -1 != 0 {
        return;
      }
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v5);
      return;
    }
    if v14 == 0 {
      return;
    }
  }
  else if v14 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[0],v14,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f72c68; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity
// Demangled: worktree_mount::worktree_storage::ensure_identity
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(mut a0: u64, mut a1: *mut (), mut a2: *mut [u8; 16], mut a3: *mut i64) -> *mut i64 // return-dupe
{
  let mut v1: u64; // d0 | ram 0x106fe7200 | stack - 0xe0
  let mut v2: u64; // d0 | ram 0x106fe7200 | stack - 0xd0 | stack - 0xe0 | x8
  let mut v3: [u8; 16]; // d0 | q0 | ram 0x106fe7200 | stack - 0x58 | stack - 0x60 | stack - 0xe0 | x0 | x1 | x8
  let mut v4: *mut i64; // stack - 0x70 | x8
  let mut v5: u64; // stack - 0x88 | stack - 0xd0 | x8
  let mut v6: *mut [u8; 16]; // stack - 0xc0 | x0 | x23 | x8
  let mut v7: *mut i64; // stack - 0xa0 | x0 | x8
  let mut v8: *mut i64; // stack - 0x50 | x0 | x8
  let mut v9: *mut [u8; 16]; // x0 | x23
  let mut v10: *mut i64; // stack - 0xc8 | x0 | x1 | x19 | x20
  let mut v11: *mut *mut i64; // x0
  let mut v12: *mut i64; // q0 | ram 0x106fe7208 | stack - 0x50 | stack - 0x80 | stack - 0xa0 | stack - 0xc8 | stack - 0xd8 | x0 | x19 | x20 | x8
  let mut v13: u64; // x2
  let mut v14: i64; // q0 | stack - 0x58 | stack - 0xa8 | x1 | x9
  let mut v15: [u8; 16]; // x1:x0
  let mut v16: *mut i64; // q0 | ram 0x106fe7208 | stack - 0xc8 | stack - 0xd8 | x0 | x1 | x19 | x20
  let mut v17: u64; // stack - 0xb8
  let mut v18: u64; // stack - 0xb0 | x8 | x9
  let mut v19: i64; // stack - 0xa8 | x1
  let mut v20: u64; // stack - 0x98
  let mut v21: *mut i64; // stack - 0x80 | stack - 0xc8 | x0 | x19 | x20
  let mut v22: [u8; 8]; // q0 | stack - 0x78 | x8
  let mut v23: u64; // stack - 0x68 | stack - 0xb0 | x9
  let mut v24: u64; // stack - 0x48
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut [u8; 16];
  if v9 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v9 = *a2;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
  v12 = dat_106fe7208;
  v1 = dat_106fe7200;
  if v10 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
  }
  v14 = a3[1];
  *v10 = *a3;
  v10[1] = v14;
  v2 = dat_106fe7200;
  v16 = dat_106fe7208;
  v6 = v9;
  v18 = SUB168(dat_107bba6e0,8);
  v17 = SUB168(dat_107bba6e0,0);
  v19 = 0x10;
  v7 = v10;
  v20 = 0x10;
  v15 = (**((a1 as i64 + 0x40) as *mut *mut *const ()))(a0,0x107e6b9d7 as *mut u8,0x70,&mut v2,2);
  v10 = SUB168(v15,8);
  if SUB168(v15,0) & 1 != 0 { // branch-flip
    if 3 <= v2 {
      if (v2 != 3 && (v16 == 0xffffffffffffffff as *mut i64)) {
        v14 = *(*v6 as *mut i64) + -1;
        *(*v6 as *mut i64) = v14;
        if v14 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v6);
        }
      }
      else if v16 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v16,1);
      }
    }
    if v18 <= 2 {
      return v10;
    }
    if (v18 != 3 && (v19 == -1)) {
      v14 = *v7;
      *v7 = v14 + -1;
      if v14 + -1 != 0 {
        return v10;
      }
      v11 = &mut v7;
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v11); // return-dupe
      return v10;
    }
    if v19 == 0 {
      return v10;
    }
    v14 = v19;
    v12 = v7;
  }
  else {
    if 3 <= v2 {
      if (v2 != 3 && (v16 == 0xffffffffffffffff as *mut i64)) {
        v14 = *(*v6 as *mut i64) + -1;
        *(*v6 as *mut i64) = v14;
        if v14 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v6);
        }
      }
      else if v16 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v16,1);
      }
    }
    if 3 <= v18 {
      if (v18 != 3 && (v19 == -1)) {
        v14 = *v7;
        *v7 = v14 + -1;
        if v14 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v7);
        }
      }
      else if v19 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v19,1);
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
    if v8 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
    }
    v14 = *((*a2 as i64 + 8) as *mut i64);
    *v8 = *(*a2 as *mut i64);
    v8[1] = v14;
    v3._8_8_ = v12 as u64;
    v3._0_8_ = v1;
    v24 = 0x10;
    (**((a1 as i64 + 0x20) as *mut *mut *const ()))(&mut v2,a0,0x107e6ba47 as *mut u8,0x3c,v3,1);
    v12 = v16;
    if v2 != 0xffffffffffffffff {
      v4 = v17 as *mut i64;
      v22._0_8_ = v6 as [u8; 8];
      v23 = v18;
      v5 = v2;
      v21 = v16;
      if 3 <= (v3._0_8_ as u64) {
        if (v3._0_8_ != 3 && (v3._8_8_ == -1)) {
          v14 = *v8;
          *v8 = v14 + -1;
          if v14 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
          }
        }
        else if v3._8_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3._8_8_,1);
        }
      }
      if (v22._0_8_ != 0 && (v12 != core::ptr::null_mut__)) {
        __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v3,v12,0x107e6ba9c as *mut u8,0xd);
        v10 = v3._8_8_ as *mut i64;
        if v3._0_8_ != -1 {
          if (v8 == 0x10 as *mut i64 && (*(v3._8_8_ as *mut i64) == *a3 && *((v3._8_8_ + 8) as *mut i64) == a3[1])) {
            if v3._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3._8_8_,v3._0_8_,1);
            }
            v14 = *v4;
            *v4 = v14 + -1;
            if v14 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v4);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v5);
            if v5 == 0 {
              return core::ptr::null_mut__;
            }
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v5 * 0x28,8);
            return core::ptr::null_mut__;
          }
          if v3._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3._8_8_,v3._0_8_,1);
          }
          v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(0x107e6baa9 as *mut u8,0x3d) as *mut i64;
        }
      }
      else {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v2);
        v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs22YO9kUvf1T_14worktree_mount(0x107e6ba83 as *mut u8,0x19,&mut v2) as *mut i64;
      }
      v14 = *v4;
      *v4 = v14 + -1;
      if v14 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v4);
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v5);
      if v5 == 0 {
        return v10;
      }
      v14 = v5 * 0x28;
      v13 = 8;
      v12 = v21;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v14,v13); // return-dupe
      return v10;
    }
    if (v3._0_8_ as u64) <= 2 {
      return v16;
    }
    v10 = v16;
    if (v3._0_8_ != 3 && (v3._8_8_ == -1)) {
      v14 = *v8;
      *v8 = v14 + -1;
      if v14 + -1 != 0 {
        return v16;
      }
      v11 = &mut v8;
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v11);
      return v10;
    }
    if v3._8_8_ == 0 {
      return v16;
    }
    v14 = v3._8_8_;
    v12 = v8;
  }
  v13 = 1;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v14,v13);
  return v10;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f73154; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage17history_parameter
// Demangled: worktree_mount::worktree_storage::history_parameter
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage17history_parameter(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: *mut u64; // x0
  let mut v2: u64; // q0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut u64;
  if v1 != core::ptr::null_mut__ {
    v2 = a1[1];
    *v1 = *a1;
    v1[1] = v2;
    a0[2] = v1 as u64;
    a0[3] = 0x10;
    *a0 = dat_106fe7200;
    a0[1] = dat_106fe7208;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f731b0; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage17migrate_residency
// Demangled: worktree_mount::worktree_storage::migrate_residency
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage17migrate_residency(mut a0: u64, mut a1: *mut *const (), mut a2: *mut *const (), mut a3: *mut [u8; 16], mut a4: u64) -> *mut i64
{
  let mut v1: [u8; 16]; // q0 | ram 0x106fe7200 | stack - 0x110 | stack - 0x167 | stack - 0x168 | stack - 0x250 | stack - 0xe8 | stack - 0xf0 | x1 | x8
  let mut v2: [u8; 8]; // q0 | stack - 0x157 | stack - 0x158 | stack - 0x15f | stack - 0x160 | stack - 0x228 | x8
  let mut v3: [u8; 16]; // q1 | stack - 0x157 | stack - 0x158 | stack - 0x15f | stack - 0x160 | stack - 0xe0 | x0 | x8
  let mut v4: *mut i64; // stack - 0x168 | stack - 0x170 | stack - 0x210 | x1 | x24 | x25
  let mut v5: u8; // stack - 0x208
  let mut v6: [u8; 7]; // stack - 0x207
  let mut v7: u8; // stack - 0x200
  let mut v8: [u8; 7]; // stack - 0x1ff
  let mut v9: *mut i64; // stack - 0x170 | stack - 0x190 | x24 | x25 | x8
  let mut v10: u8; // stack - 0x120
  let mut v11: u8; // stack - 0x120 | stack - 0x1c0
  let mut v12: u8; // stack - 0x150
  let mut v13: u8; // stack - 0x138 | stack - 0x1d8
  let mut v14: [u64; 4]; // stack - 0xa0
  let mut v15: i64; // stack - 0xd0 | x8
  let mut v16: u8; // stack - 0x138
  let mut v17: *mut i64; // d0 | stack - 0x168 | stack - 0x170 | stack - 0x210 | x1 | x25
  let mut v18: [*mut i64; 2]; // stack - 0x220 | x8
  let mut v19: *mut i64; // stack - 0x170 | stack - 0x238 | x8
  let mut v20: *mut u64; // stack - 0xe0 | x0
  let mut v21: u64; // x0 | x8
  let mut v22: *mut i64; // stack - 0x160 | stack - 0x170 | stack - 0x230 | x0 | x1 | x11 | x21 | x25
  let mut v23: *mut i64; // stack - 0x170 | x0 | x21 | x25
  let mut v24: u64; // x1
  let mut v25: u64; // q0 | x2
  let mut v26: u64; // stack - 0x200 | stack - 0xe8 | x1 | x10 | x8 | x9
  let mut v27: [u8; 16]; // q0 | stack - 0x210
  let mut v28: [u8; 16]; // q0 | ram 0x106fe7200 | stack - 0x110 | stack - 0x250 | x1:x0
  let mut v29: *mut i64; // stack - 0x230 | x0 | x21 | x8
  let mut v30: u8; // stack - 0x168 | stack - 0x208 | w8
  let mut v31: [u8; 7]; // stack - 0x167 | stack - 0x207
  let mut v32: u8; // stack - 0x160 | stack - 0x200
  let mut v33: [u8; 7]; // stack - 0x15f | stack - 0x1ff
  let mut v34: u8; // stack - 0x158 | stack - 0x1f8
  let mut v35: [u8; 7]; // stack - 0x157 | stack - 0x1f7
  let mut v36: u8; // stack - 0x150 | stack - 0x1f0
  let mut v37: [u8; 7]; // stack - 0x14f | stack - 0x1ef
  let mut v38: u8; // stack - 0x148 | stack - 0x1e8
  let mut v39: [u8; 7]; // stack - 0x147 | stack - 0x1e7
  let mut v40: u8; // stack - 0x140 | stack - 0x1e0
  let mut v41: [u8; 7]; // stack - 0x13f | stack - 0x1df
  let mut v42: [u8; 7]; // stack - 0x137 | stack - 0x1d7
  let mut v43: u8; // stack - 0x130 | stack - 0x1d0
  let mut v44: [u8; 7]; // stack - 0x127 | stack - 0x1c7
  let mut v45: [u8; 7]; // stack - 0x11f | stack - 0x1bf
  let mut v46: u8; // stack - 0x118 | stack - 0x1b8
  let mut v47: [u8; 7]; // stack - 0x10f | stack - 0x1af
  let mut v48: u8; // stack - 0x108 | stack - 0x1a8
  let mut v49: [u8; 7]; // stack - 0x107 | stack - 0x1a7
  let mut v50: *mut u64; // q0 | stack - 0x100 | stack - 0x1a0 | x8
  let mut v51: *mut i64; // d0 | stack - 0x190
  let mut v52: u64; // q0 | stack - 0x188
  let mut v53: [u8; 16]; // q1 | stack - 0x160 | stack - 0x180
  let mut v54: u8; // stack - 0x168 | w8
  let mut v55: [u8; 7]; // stack - 0x167
  let mut v56: u8; // stack - 0x160 | stack - 0x208
  let mut v57: [u8; 7]; // stack - 0x15f | stack - 0x207
  let mut v58: u8; // stack - 0x158 | stack - 0x200
  let mut v59: [u8; 7]; // stack - 0x157 | stack - 0x1ff
  let mut v60: [u8; 7]; // stack - 0x14f
  let mut v61: u8; // stack - 0x128 | stack - 0x148
  let mut v62: [u8; 7]; // stack - 0x127 | stack - 0x147
  let mut v63: u8; // stack - 0x140
  let mut v64: [u8; 7]; // stack - 0x13f
  let mut v65: [u8; 7]; // stack - 0x137
  let mut v66: u8; // stack - 0x130 | stack - 0x1d0
  let mut v67: [u8; 7]; // stack - 0x12f
  let mut v68: u8; // stack - 0x128 | stack - 0x148
  let mut v69: [u8; 7]; // stack - 0x127 | stack - 0x147 | stack - 0x1c7
  let mut v70: [u8; 7]; // stack - 0x11f
  let mut v71: u8; // stack - 0x118
  let mut v72: u8; // stack - 0x110
  let mut v73: [u8; 7]; // stack - 0x10f
  let mut v74: u8; // stack - 0x108
  let mut v75: [u8; 7]; // stack - 0x107
  let mut v76: *mut u64; // q0 | stack - 0x100 | x0 | x8
  let mut v77: u64; // stack - 0xf8
  let mut v78: u64; // stack - 0xc8 | x1
  let mut v79: u64; // stack - 0xc0 | x2
  let mut v80: u64; // stack - 0xb8 | x0
  let mut v81: u64; // d0 | stack - 0xb0
  let mut v82: u64; // q0 | stack - 0xa8
  let mut v83: u64; // stack - 0x80 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut u64;
  v28 = dat_106fe7200;
  if v20 == core::ptr::null_mut__ {
// label_102f738a8:
    v28 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
    v24 = SUB168(v28,8);
    v21 = SUB168(v28,0);
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v21,v24,0x109681328); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v25 = *(&mut a3[4][8] as *mut u64);
  *v20 = *(a3[4] as *mut u64);
  v20[1] = v25;
  v1._0_16_ = dat_106fe7200;
  v3._8_8_ = 0x10;
  v3._0_8_ = v20 as u64;
  (*a1)(&mut v9,a0,0x107e6bae6 as *mut u8,0x34,v1,1);
  v22 = CONCAT71(v55,v54) as *mut i64;
  if v9 != 0xffffffffffffffff as *mut i64 { // branch-flip
    v2._1_7_ = v57;
    v2[0] = v56;
    v2[8] = v58;
    v2._9_7_ = v59;
    v19 = v9;
    v29 = v22;
    if 3 <= (v1._0_8_ as u64) {
      if (v1._0_8_ != 3 && (v1._8_8_ == -1)) {
        v26 = *(v3._0_8_ as *mut i64);
        *(v3._0_8_ as *mut i64) = v26 + -1;
        if v26 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v3);
        }
      }
      else if v1._8_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3._0_8_,v1._8_8_,1);
      }
    }
    if v2._0_8_ != 0 { // branch-flip
      v1._8_8_ = 5;
      v1._0_8_ = 0x107e6bb43;
      if v29[4] != 0 {
        v21 = 0;
        v26 = v29[4] * 0x18;
        v22 = (v29[3] + 0x20) as *mut i64;
        loop {
          if (*v22 == 5 && (*(v22[-1] as *mut i32) == 0x74617473 && *(&mut (v22[-1] as *mut i32)[1] as *mut u8) == b'e')) {
            v24 = v29[2];
            if v24 <= v21 {
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v21,v24,0x109681328);
            }
            if *((v29[1] + v21 * 0x20) as *mut i64) != 0 { // branch-flip
              __RNvXss_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionINtNtCshxvaOLs88l5_5alloc3vec3VechENtB5_12FromSqlValue14from_sql_value(&mut v9,v29[1] + v21 * 0x20);
              v4 = v9;
              v22 = CONCAT71(v55,v54) as *mut i64;
              if v9 != 0xffffffffffffffff as *mut i64 {
                __RNvYNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22StoredRetainedWorktreeNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedB6_(&mut v9,v22,CONCAT71(v57,v56));
                if v54 != 0x2 { // branch-flip
                  v43 = v66;
                  v42 = v65;
                  v11 = v10;
                  v44 = v69;
                  v46 = v71;
                  v45 = v70;
                  v47 = v73;
                  v49 = v75;
                  v48 = v74;
                  v50 = v76;
                  v32 = v56;
                  v31 = v55;
                  v34 = v58;
                  v33 = v57;
                  v36 = v12;
                  v35 = v59;
                  v38 = v61;
                  v37 = v60;
                  v40 = v63;
                  v39 = v62;
                  v13 = v16;
                  v41 = v64;
                  v17 = v9;
                  v30 = v54;
                  v51 = *(*a3 as *mut *mut i64);
                  v52 = *((*a3 as i64 + 8) as *mut u64);
                  v53._0_16_ = a3[1];
                  __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v10,&mut v11);
                  (**(CONCAT71(v37,v36) as *mut *mut *const ()))(&mut v12,&mut v13,CONCAT71(v39,v38),CONCAT71(v41,v40));
                  v55 = ((v52 as u64) >> 8) as [u8; 7];
                  v54 = v52 as u8;
                  v9 = v51;
                  v59 = SUB167(v53._0_16_,9);
                  v58 = SUB161(v53._0_16_,8);
                  v57 = SUB167(v53._0_16_,1);
                  v56 = SUB161(v53._0_16_,0);
                  __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v14,&mut a3[5]);
                  v81 = CONCAT71(v67,v66);
                  v82 = CONCAT71(v69,v68);
                  v1[8] = v54;
                  v1._0_8_ = v9 as u64;
                  v1._9_7_ = v55;
                  v3._1_7_ = v57;
                  v3[0] = v56;
                  v3[8] = v58;
                  v3._9_7_ = v59;
                  (**(CONCAT71(v60,v12) as *mut *mut *const ()))(&mut v15,&mut v16,CONCAT71(v62,v61),CONCAT71(v64,v63));
                  if __RNvXs2_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs22YO9kUvf1T_14worktree_mount(v1,a3) != 0 {
                    if 2 <= v83 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v83 << 5,8);
                    }
                    (**((v15 + 0x20) as *mut *mut *const ()))(v80,v78,v79);
                    if (0x2 as *mut u64) <= v76 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v70,v10),(v76 as i64) << 5,8);
                    }
                    (**((CONCAT71(v60,v12) + 0x20) as *mut *mut *const ()))(CONCAT71(v65,v16),CONCAT71(v62,v61),CONCAT71(v64,v63));
                    if (0x2 as *mut u64) <= v50 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v45,v11),(v50 as i64) << 5,8);
                    }
                    (**((CONCAT71(v37,v36) + 0x20) as *mut *mut *const ()))(CONCAT71(v42,v13),CONCAT71(v39,v38),CONCAT71(v41,v40));
                    if v4 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v4,1);
                    }
                    /* kuna: unstructured goto to label_102f735b8 */ panic!("kuna: unstructured goto to label_102f735b8");
                  }
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtBG_8worktree8WorktreeEECs22YO9kUvf1T_14worktree_mount(v1);
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtBG_8worktree8WorktreeEECs22YO9kUvf1T_14worktree_mount(&mut v9);
                  v23 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(0x107e6bb48 as *mut u8,0x30) as *mut i64;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22StoredRetainedWorktreeEBF_(&mut v17);
                }
                else {
                  v54 = 0x2;
                  v23 = v9;
                }
                if v4 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v4,1);
                }
                v26 = *v18[0] + -1;
                *v18[0] = v26;
                v22 = v23;
                /* kuna: unstructured goto to label_102f733b8 */ panic!("kuna: unstructured goto to label_102f733b8");
              }
            }
            else {
// label_102f735b8:
              v81 = *(a3[4] as *mut u64);
              v82 = *(&mut a3[4][8] as *mut u64);
              v1._0_16_ = *a3;
              v3._0_16_ = a3[1];
              __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v14,&mut a3[5]);
              (*(**(a3[2] as *mut *mut u64) as *mut *const ()))(&mut v15,&mut a3[3][8],*(&mut a3[2][8] as *mut u64),*(a3[3] as *mut u64));
              v17 = core::ptr::null_mut__;
              v31 = 0;
              v30 = 0x1;
              v33 = 0;
              v32 = 0;
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v17,0,1,1,1);
              *((CONCAT71(v31,v30) + CONCAT71(v33,v32)) as *mut u8) = 0x91;
              v26 = CONCAT71(v33,v32) + 1;
              v33 = (v26 >> 8) as [u8; 7];
              v32 = v26 as u8;
              v22 = __RINvXs_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v1,&mut v17) as *mut i64;
              v8 = v33;
              v7 = v32;
              v6 = v31;
              v5 = v30;
              if v22 != core::ptr::null_mut__ { // branch-flip
                if v17 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v31,v30),v17,1);
                }
              }
              else {
                v4 = v17;
                v22 = CONCAT71(v31,v30) as *mut i64;
                if v17 != 0xffffffffffffffff as *mut i64 {
                  v27 = a3[4];
                  v31 = SUB167(v27,9);
                  v30 = SUB161(v27,8);
                  v17 = SUB168(v27,0);
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v76 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut u64;
                  if v76 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_102f738a8 */ panic!("kuna: unstructured goto to label_102f738a8");
                  }
                  *v76 = v17 as u64;
                  v76[1] = CONCAT71(v31,v30);
                  v9 = 0x4 as *mut i64;
                  v55 = ((v4 as u64) >> 8) as [u8; 7];
                  v54 = v4 as u8;
                  v57 = v6;
                  v56 = v5;
                  v59 = v8;
                  v58 = v7;
                  v60 = 0;
                  v12 = 1;
                  v62 = ((a4 as u64) >> 8) as [u8; 7];
                  v61 = a4 as u8;
                  v67 = 0;
                  v66 = 1;
                  v75 = SUB167(v28,9);
                  v74 = SUB161(v28,8);
                  v73 = SUB167(v28,1);
                  v72 = SUB161(v28,0);
                  v77 = 0x10;
                  v68 = v61;
                  v69 = v62;
                  v28 = (*a2)(a0,0x107e6bb78 as *mut u8,0x83,&mut v9,4);
                  v22 = SUB168(v28,8);
                  if SUB168(v28,0) != 1 {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs22YO9kUvf1T_14worktree_mount(&mut v9,4);
                    if 2 <= v83 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v83 << 5,8);
                    }
                    (**((v15 + 0x20) as *mut *mut *const ()))(v80,v78,v79);
                    v26 = *v18[0];
                    *v18[0] = v26 + -1;
                    if v26 + -1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v18);
                    }
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v19);
                    if v19 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v19 as i64 * 0x28,8);
                    }
                    v22 = core::ptr::null_mut__;
                    v21 = *(a3[7] as *mut u64);
                    /* kuna: unstructured goto to label_102f73834 */ panic!("kuna: unstructured goto to label_102f73834");
                  }
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs22YO9kUvf1T_14worktree_mount(&mut v9,4);
                }
              }
              if 2 <= v83 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v83 << 5,8);
              }
              (**((v15 + 0x20) as *mut *mut *const ()))(v80,v78,v79);
            }
            v26 = *v18[0] + -1;
            *v18[0] = v26;
            /* kuna: unstructured goto to label_102f733b8 */ panic!("kuna: unstructured goto to label_102f733b8");
          }
          v21 += 1;
          v22 = &mut v22[3];
          v26 -= 0x18;
          if !(v26 != 0) {
            break;
          }
        }
      }
      v9 = v1 as *mut i64;
      v55 = 0x102f822;
      v54 = b'P';
      v22 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a3cc7,&mut v9) as *mut i64;
      v26 = *v18[0] + -1;
      *v18[0] = v26;
    }
    else {
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v9);
      v22 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs22YO9kUvf1T_14worktree_mount(0x107e6bb1a as *mut u8,0x29,&mut v9) as *mut i64;
      v26 = *v18[0] + -1;
      *v18[0] = v26;
    }
// label_102f733b8:
    if v26 == 0 {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v18);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v19);
    if v19 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102f73758 */ panic!("kuna: unstructured goto to label_102f73758");
    }
    v25 = 8;
    v26 = v19 as i64 * 0x28;
  }
  else {
    if (v1._0_8_ as u64) <= 2 {
      /* kuna: unstructured goto to label_102f73758 */ panic!("kuna: unstructured goto to label_102f73758");
    }
    if (v1._0_8_ != 3 && (v1._8_8_ == -1)) {
      v26 = *(v3._0_8_ as *mut i64);
      *(v3._0_8_ as *mut i64) = v26 + -1;
      if v26 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v3);
      }
      /* kuna: unstructured goto to label_102f73758 */ panic!("kuna: unstructured goto to label_102f73758");
    }
    if v1._8_8_ == 0 {
      /* kuna: unstructured goto to label_102f73758 */ panic!("kuna: unstructured goto to label_102f73758");
    }
    v25 = 1;
    v29 = v3._0_8_ as *mut i64;
    v26 = v1._8_8_;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v26,v25);
// label_102f73758:
  v21 = *(a3[7] as *mut u64);
// label_102f73834:
  if 2 <= v21 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a3[5] as *mut u64),v21 << 5,8);
  }
  (**((*(a3[2] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut a3[3][8] as *mut u64),*(&mut a3[2][8] as *mut u64),*(a3[3] as *mut u64));
  return v22;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f738c0; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18retained_worktrees
// Demangled: worktree_mount::worktree_storage::retained_worktrees
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18retained_worktrees(mut a0: *mut u64)
{
  let mut v1: u64; // tmp
  let mut v2: *mut *const (); // stack - 0x50 | stack - 0xa0 | x8
  let mut v3: u64; // stack - 0x58 | stack - 0x80 | w8 | x20 | x8 | x9
  let mut v4: *mut *const (); // stack - 0x50 | x0 | x21 | x8
  let mut v5: *mut i64; // q0 | stack - 0x68 | x8
  let mut v6: u64; // stack - 0x7c | stack - 0x80
  let mut v7: i64; // x9
  let mut v8: *mut *const (); // pc | stack - 0x50 | x21
  let mut v9: *mut *const (); // stack - 0x50 | stack - 0x98 | x8
  let mut v10: u64; // stack - 0x90
  let mut v11: *mut *const (); // stack - 0x88 | x10
  let mut v12: *mut *const (); // stack - 0x50 | stack - 0x78 | x8
  let mut v13: u64; // stack - 0x38 | stack - 0x60 | x10
  let mut v14: i64; // stack - 0x48 | stack - 0x70 | x10
  let mut v15: *mut *const (); // stack - 0x40
  let mut v16: u64; // stack - 0x38 | x10
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction3sql(&mut v3);
  v1 = v3 as u64;
  if v3 == core::ptr::null_mut__ {
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v4);
// label_102f73940:
    *a0 = 0;
    a0[1] = 0x10;
    a0[2] = 0;
    return;
  }
  v8 = v4;
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v3,v3,v4,_worktree_mount_schema_version_deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x1d);
  if v3 as i32 == 1 {
    /* kuna: unstructured goto to label_102f7391c */ panic!("kuna: unstructured goto to label_102f7391c");
  }
  v6 = CONCAT44(v6._4_4_,v3._4_4_);
  if 4 <= v3._4_4_ {
    v3 = &mut v6;
    v4 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
    v14 = 0x107e6aaa4;
    v15 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
    v4 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a2f0b,&mut v3) as *mut *const ();
    /* kuna: unstructured goto to label_102f7391c */ panic!("kuna: unstructured goto to label_102f7391c");
  }
  __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v3,v1,*(&mut v8[0x18] as *mut u64),_app_shared_worktreesapp_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x14);
  if v3 as u8 != 0x1 {
    if v3 as u64 & 0x100 != 0 {
// label_102f73b14:
      v4 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_worktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x5f) as *mut *const ();
// label_102f7391c:
      *a0 = 0xffffffffffffffff;
      a0[1] = v4 as u64;
      return;
    }
    __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v3,v1,*(&mut v8[0x18] as *mut u64),_app_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
    if v3 as u8 != 0x1 {
      if v3 as u64 & 0x100 != 0 {
        /* kuna: unstructured goto to label_102f73b14 */ panic!("kuna: unstructured goto to label_102f73b14");
      }
      __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v3,v1,*(&mut v8[0x18] as *mut u64),_app_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
      if v3 as u8 != 0x1 {
        if v3 as u64 & 0x100 != 0 {
          /* kuna: unstructured goto to label_102f73b14 */ panic!("kuna: unstructured goto to label_102f73b14");
        }
        v8 = *(&mut v8[0x18] as *mut *mut *const ());
        __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v3,v1,v8,_app_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xd);
        if v3 as u64 & 1 == 0 {
          if v3 as u64 & 0x100 == 0 {
            /* kuna: unstructured goto to label_102f73940 */ panic!("kuna: unstructured goto to label_102f73940");
          }
          (*v8)(&mut v3,v1,_SELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x94,8,0);
          if v3 != 0xffffffffffffffff as *mut u64 {
            v5 = v15 as *mut i64;
            v13 = v16;
            v6 = v3 as u64;
            v12 = v4;
            v11 = &mut v4[v14 * 0x28];
            v2 = v4;
            v9 = v4;
            v10 = v3 as u64;
            __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENCNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18retained_worktrees0ENtB2W_16RetainedWorktreeINtNtB6_6result6ResultNtNtB6_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorENCINvXso_B4x_IB4v_INtB1b_3VecB46_EB5h_EINtNtNtB4_6traits7collect12FromIteratorIB4v_B46_B5h_EE9from_iterBQ_E0B63_EB2Y_(a0,&mut v2);
            v7 = *v5;
            *v5 = v7 + -1;
            if v7 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v5);
              return;
            }
            return;
          }
          /* kuna: unstructured goto to label_102f73a30 */ panic!("kuna: unstructured goto to label_102f73a30");
        }
      }
    }
  }
  v3 = 0xffffffffffffffff as *mut u64;
// label_102f73a30:
  *a0 = v3 as u64;
  a0[1] = v4 as u64;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f73b28; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18set_cloud_identity
// Demangled: worktree_mount::worktree_storage::set_cloud_identity
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18set_cloud_identity(mut a0: u64, mut a1: *mut (), mut a2: *mut i64, mut a3: u64, mut a4: u64) -> *mut () // return-dupe
{
  let mut v1: [u8; 8]; // q0 | stack - 0x118 | stack - 0xcc | stack - 0xd0 | x8
  let mut v2: [u8; 16]; // d0 | q0 | stack - 0x80 | stack - 0x88 | stack - 0xa0
  let mut v3: *mut u8; // stack - 0xe0 | x19
  let mut v4: *mut (); // stack - 0xd8 | x20 | x21
  let mut v5: *mut u8; // stack - 0xe0 | x19 | x8
  let mut v6: [u8; 16]; // q0 | ram 0x106fe7200 | stack - 0x100 | stack - 0x150 | stack - 0xf8 | x1 | x25 | x26 | x8
  let mut v7: *mut i64; // stack - 0x110 | x8
  let mut v8: *mut u8; // stack - 0x128 | stack - 0xe0 | x8
  let mut v9: u64; // stack - 0x140 | x3
  let mut v10: u64; // stack - 0x88
  let mut v11: *mut i64; // stack - 0xf0 | x0 | x8
  let mut v12: u32; // stack - 0xd0
  let mut v13: *mut i64; // stack - 0xb0 | x0 | x8
  let mut v14: [u8; 9]; // stack - 0x69
  let mut v15: i32; // w0 | w21
  let mut v16: *mut i64; // x0 | x21
  let mut v17: *mut (); // stack - 0xd8 | x0 | x1 | x20 | x21
  let mut v18: i64; // q0 | x9
  let mut v19: i64; // stack - 0x100 | x25
  let mut v20: *mut (); // x26
  let mut v21: [u8; 16]; // q0 | ram 0x106fe7200 | stack - 0x150 | x1:x0
  let mut v22: u64; // stack - 0x138 | x4
  let mut v23: *mut (); // stack - 0x120 | stack - 0xd8 | x21
  let mut v24: u64; // stack - 0x108 | stack - 0xc0 | x9
  let mut v25: u64; // stack - 0xe8
  let mut v26: *mut (); // stack - 0xd8 | x1 | x20 | x21
  let mut v27: u32; // stack - 0xcc
  let mut v28: u64; // stack - 0x90 | stack - 0xc8 | x8
  let mut v29: [u8; 16]; // q0 | ram 0x106fe7200 | stack - 0x150 | stack - 0xb8 | stack - 0xc0 | x1 | x8 | x9
  let mut v30: u64; // stack - 0xa8
  let mut v31: u64; // stack - 0x78 | stack - 0x90 | x8
  let mut v32: u64; // stack - 0x80
  let mut v33: u64; // stack - 0x78 | x8
  
  v9 = a3;
  v22 = a4;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
  v21 = dat_106fe7200;
  if v16 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v18 = a2[1];
  *v16 = *a2;
  v16[1] = v18;
  v6._0_16_ = dat_106fe7200;
  v11 = v16;
  v25 = 0x10;
  (**((a1 as i64 + 0x20) as *mut *mut *const ()))(&mut v5,a0,_SELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x40,v6,1);
  v17 = v26;
  if v5 == 0xffffffffffffffff as *mut u8 {
    if (v6._0_8_ as u64) <= 2 {
      return v26;
    }
    if (v6._0_8_ != 3 && (v6._8_8_ == -1)) {
      v18 = *v11;
      *v11 = v18 + -1;
      if v18 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v11);
        return v26;
      }
      return v26;
    }
    if v6._8_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v6._8_8_,1);
      return v26;
    }
    return v26;
  }
  v1._4_4_ = v27;
  v1._0_4_ = v12;
  v7 = v28 as *mut i64;
  v24 = v29._0_8_;
  v8 = v5;
  v23 = v26;
  if 3 <= (v6._0_8_ as u64) {
    if (v6._0_8_ != 3 && (v6._8_8_ == -1)) {
      v18 = *v11;
      *v11 = v18 + -1;
      if v18 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v11);
      }
    }
    else if v6._8_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v6._8_8_,1);
    }
  }
  if (v1._0_8_ == 0 || (v17 == core::ptr::null_mut__)) {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v5);
    v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs22YO9kUvf1T_14worktree_mount(_worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x2b,&mut v5) as *mut ();
    /* kuna: unstructured goto to label_102f73c5c */ panic!("kuna: unstructured goto to label_102f73c5c");
  }
  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs22YO9kUvf1T_14worktree_mount(&mut v5,v17,_cloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x11);
  v4 = v26;
  v3 = v5;
  if v5 == 0xfffffffffffffffe as *mut u8 {
    v17 = v26;
    /* kuna: unstructured goto to label_102f73c5c */ panic!("kuna: unstructured goto to label_102f73c5c");
  }
  if v5 != 0xffffffffffffffff as *mut u8 { // branch-flip
    v16 = CONCAT44(v27,v12) as *mut i64;
    v6._0_16_ = ZEXT816(1) << 0x40;
    v11 = core::ptr::null_mut__;
    v12 = 0x60000020;
    v27 = 0;
    v5 = v6;
    v26 = 0x109681558 as *mut ();
    if __RNvXs75_Csakq3HPjOKnm_10entity_idsNtB6_10WorktreeIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v9,&mut v5) != 0 {
      /* kuna: unstructured goto to label_102f74060 */ panic!("kuna: unstructured goto to label_102f74060");
    }
    v19 = v6._0_8_;
    v20 = v6._8_8_ as *mut ();
    if v16 != v11 {
      /* kuna: unstructured goto to label_102f74084 */ panic!("kuna: unstructured goto to label_102f74084");
    }
    v15 = memcmp(v4,v6._8_8_ as *mut (),v16 as u64);
    if v19 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v19,1);
    }
    if v15 == 0 {
      /* kuna: unstructured goto to label_102f73d24 */ panic!("kuna: unstructured goto to label_102f73d24");
    }
// label_102f74098:
    v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x33) as *mut ();
  }
  else {
// label_102f73d24:
    v10 = 0;
    v32 = 1;
    v33 = 0;
    v11 = 0x60000020 as *mut i64;
    v6._8_8_ = 0x109681558;
    v6._0_8_ = &mut v10 as u64;
    if __RNvXs75_Csakq3HPjOKnm_10entity_idsNtB6_10WorktreeIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v9,v6) != 0 {
// label_102f74060:
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x37,v14,0x109681468,0x109681588);
// label_102f74084:
      if v19 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v19,1);
      }
      /* kuna: unstructured goto to label_102f74098 */ panic!("kuna: unstructured goto to label_102f74098");
    }
    v2._8_8_ = v32;
    v2._0_8_ = v10;
    v31 = v33;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
    if v13 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
    }
    v18 = a2[1];
    *v13 = *a2;
    v13[1] = v18;
    v5 = 0x3 as *mut u8;
    v26 = v2._0_8_ as *mut ();
    v27 = SUB164(v2._0_16_,0xc);
    v12 = SUB164(v2._0_16_,8);
    v28 = v31;
    v29._0_16_ = v21;
    v30 = 0x10;
    v21 = (**((a1 as i64 + 0x40) as *mut *mut *const ()))(a0,_UPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x43,&mut v5,2);
    v17 = SUB168(v21,8);
    if SUB168(v21,0) & 1 == 0 {
      if (0x3 as *mut u8) <= v5 {
        if (v5 != 0x3 as *mut u8 && (v26 == 0xffffffffffffffff as *mut ())) {
          v18 = *(CONCAT44(v27,v12) as *mut i64) + -1;
          *(CONCAT44(v27,v12) as *mut i64) = v18;
          if v18 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v12);
          }
        }
        else if v26 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v27,v12),v26,1);
        }
      }
      if 3 <= (v29._0_8_ as u64) {
        if (v29._0_8_ != 3 && (v29._8_8_ == -1)) {
          v18 = *v13;
          *v13 = v18 + -1;
          if v18 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v13);
          }
        }
        else if v29._8_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v29._8_8_,1);
        }
      }
      if 1 <= (v3 as i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3,1);
      }
      v18 = *v7;
      *v7 = v18 + -1;
      if v18 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v7);
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v8);
      if v8 == core::ptr::null_mut__ {
        return core::ptr::null_mut__;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v8 as i64 * 0x28,8);
      return core::ptr::null_mut__;
    }
    if (0x3 as *mut u8) <= v5 {
      if (v5 != 0x3 as *mut u8 && (v26 == 0xffffffffffffffff as *mut ())) {
        v18 = *(CONCAT44(v27,v12) as *mut i64) + -1;
        *(CONCAT44(v27,v12) as *mut i64) = v18;
        if v18 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v12);
        }
      }
      else if v26 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v27,v12),v26,1);
      }
    }
    if 3 <= (v29._0_8_ as u64) {
      if (v29._0_8_ != 3 && (v29._8_8_ == -1)) {
        v18 = *v13;
        *v13 = v18 + -1;
        if v18 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v13);
        }
      }
      else if v29._8_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v29._8_8_,1);
      }
    }
    if v3 == 0xffffffffffffffff as *mut u8 {
      /* kuna: unstructured goto to label_102f73c5c */ panic!("kuna: unstructured goto to label_102f73c5c");
    }
  }
  if v3 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3,1);
  }
// label_102f73c5c:
  v18 = *v7;
  *v7 = v18 + -1;
  if v18 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v7);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v8);
  if v8 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v8 as i64 * 0x28,8);
  }
  return v17;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f740c0; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage21ensure_not_reclaiming
// Demangled: worktree_mount::worktree_storage::ensure_not_reclaiming
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage21ensure_not_reclaiming(mut a0: u64, mut a1: *mut [u8; 16]) -> u64
{
  let mut v1: u8; // stack - 0x40 | w8
  let mut v2: [u8; 16]; // q0 | stack - 0x30
  let mut v3: u8; // stack - 0x3f | w8
  let mut v4: u64; // stack - 0x38
  
  v2._0_16_ = *a1;
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction21history_is_reclaiming(&mut v1,a0,v2);
  if v1 == 0x1 {
    return v4;
  }
  if v3 != 0x1 {
    return 0;
  }
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22HistoryReclaimingErrorE4fromB1n_(a1);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f74140; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage21has_retained_worktree
// Demangled: worktree_mount::worktree_storage::has_retained_worktree
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage21has_retained_worktree(mut a0: *mut u16, mut a1: u64, mut a2: *mut i64) // return-dupe x4
{
  let mut v1: i64; // stack - 0xb0 | x8 | x9
  let mut v2: u8; // stack - 0x88 | w8
  let mut v3: i64; // stack - 0x80 | x8
  let mut v4: [u8; 16]; // q0 | ram 0x106fe7200 | stack - 0x58 | stack - 0x60 | x1 | x8
  let mut v5: *mut i64; // stack - 0x98 | x9
  let mut v6: *mut i64; // stack - 0x50 | x0 | x23 | x8
  let mut v7: bool; // tmpzr | w8 | zr
  let mut v8: *mut i64; // stack - 0x50 | x0 | x23 | x8
  let mut v9: i64; // stack - 0x58 | x1 | x20 | x8 | x9
  let mut v10: *mut *const (); // pc | x21
  let mut v11: i64; // q0
  let mut v12: i64; // stack - 0x80 | stack - 0xa8 | x8
  let mut v13: [u8; 8]; // q0 | stack - 0x78 | stack - 0xa0 | x8
  let mut v14: u64; // stack - 0x68 | stack - 0x90 | x10
  let mut v15: u8; // stack - 0x87 | w8
  let mut v16: [u8; 6]; // stack - 0x86
  let mut v17: [u8; 16]; // q0 | stack - 0x78 | stack - 0xa0
  let mut v18: u64; // stack - 0x68 | x10
  let mut v19: u64; // stack - 0x48
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction3sql(&mut v2);
  v9 = CONCAT62(v16,CONCAT11(v15,v2));
  if v9 != 0 { // branch-flip
    v10 = *((v3 + 0x18) as *mut *mut *const ());
    __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v2,v9,v10,_app_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xd);
    if v2 == 0x1 {
      *(&mut a0[4] as *mut i64) = v3;
      *(a0 as *mut u8) = 1;
      return;
    }
    if v15 & 1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
      if v8 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v11 = a2[1];
      *v8 = *a2;
      v8[1] = v11;
      v4._0_16_ = dat_106fe7200;
      v6 = v8;
      v19 = 0x10;
      (*v10)(&mut v2,v9,_SELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x4f,v4,1);
      v1 = CONCAT62(v16,CONCAT11(v15,v2));
      if v1 != -1 { // branch-flip
        v13._0_16_ = v17._0_16_;
        v14 = v18;
        v12 = v3;
        v13._0_8_ = SUB168(v17._0_16_,0);
        v5 = SUB168(v17._0_16_,8);
        v7 = v13._0_8_ != 0;
        *((a0 as i64 + 1) as *mut bool) = v7;
        *(a0 as *mut u8) = 0;
        v9 = *v5;
        *v5 = v9 + -1;
        if v9 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v5);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v1);
        if v1 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v1 * 0x28,8);
        }
        if (v4._0_8_ as u64) <= 2 {
          return;
        }
        if v4._0_8_ != 3 { // branch-flip
          if v4._8_8_ == -1 {
            v9 = *v6;
            *v6 = v9 + -1;
            if v9 + -1 != 0 {
              return;
            }
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v6);
            return;
          }
          if v4._8_8_ == 0 {
            return;
          }
        }
        else if v4._8_8_ == 0 {
          return;
        }
        v8 = v6;
        v9 = v4._8_8_;
      }
      else {
        *(&mut a0[4] as *mut i64) = v3;
        *(a0 as *mut u8) = 1;
        v9 = 0x10;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v9,1);
      return;
    }
  }
  else {
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
  }
  *a0 = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f74370; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22ensure_identity_tables
// Demangled: worktree_mount::worktree_storage::ensure_identity_tables
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22ensure_identity_tables(mut a0: u64, mut a1: *mut ()) -> u64
{
  let mut v1: u64; // stack - 0x50
  let mut v2: [u8; 16]; // x1:x0
  let mut v3: *mut u8; // stack - 0x48
  let mut v4: u64; // stack - 0x40
  let mut v5: *mut *const (); // stack - 0x38
  
  v2 = (**((a1 as i64 + 0x40) as *mut *mut *const ()))(a0,_CREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x131,8,0);
  if SUB168(v2,0) == 1 {
    return SUB168(v2,8);
  }
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry29register_non_retaining_column(_app_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xd,_history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,10);
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry29register_non_retaining_column(_app_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xd,0x107e6ba9c as *mut u8,0xd);
  v4 = 0x38;
  v5 = __RNvYNCINvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtBa_16AppTableRegistry25register_versioned_columnNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22StoredRetainedWorktreeE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceB1J_;
  v1 = 0;
  v3 = _worktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_;
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry8register(_app_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xd,0x107e6bb43 as *mut u8,5,&mut v1);
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry29register_non_retaining_column(_app_shared_worktreesapp_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x14,_history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,10);
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry29register_non_retaining_column(_app_shared_worktreesapp_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x14,_timeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xb);
  v4 = 0x35;
  v5 = __RNvYNCINvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtBa_16AppTableRegistry25register_versioned_columnNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage19LegacyRegistryEntryE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceB1J_;
  v1 = 0;
  v3 = _worktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_;
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry8register(_app_shared_worktreesapp_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x14,0x107e6bb43 as *mut u8,5,&mut v1);
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f744b8; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22ensure_worktree_tables
// Demangled: worktree_mount::worktree_storage::ensure_worktree_tables
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22ensure_worktree_tables(mut a0: u64, mut a1: *mut ()) -> u64
{
  let mut v1: u64; // stack - 0x40 | w8 | x8
  let mut v2: u32; // stack - 0x3c | stack - 0x44 | w8
  let mut v3: *mut *const (); // stack - 0x38
  let mut v4: u64; // stack - 0x30
  let mut v5: *mut *const (); // stack - 0x28
  
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v1,a0,*((a1 as i64 + 0x38) as *mut u64),_worktree_mount_schema_version_deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x1d);
  if v1 as i32 == 1 {
    return v3 as u64;
  }
  v2 = v1._4_4_;
  if v1._4_4_ <= 3 {
    return __RNvCs22YO9kUvf1T_14worktree_mount19ensure_mount_tables(a0,a1); // tail-call
  }
  v1 = &mut v2;
  v3 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
  v4 = 0x107e6aaa4;
  v5 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
  return __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a2f0b,&mut v1);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f7456c; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage24release_expired_worktree
// Demangled: worktree_mount::worktree_storage::release_expired_worktree
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage24release_expired_worktree(mut a0: *mut u8, mut a1: u64, mut a2: *mut ()) // return-dupe x2
{
  let mut v1: u64; // stack - 0xe0 | x20
  let mut v2: u64; // stack - 0xd8 | x23
  let mut v3: u64; // d0 | ram 0x106fe7200 | stack - 0x140 | x8
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0xe0 | x20 | x23
  let mut v5: [u64; 4]; // stack - 0x90
  let mut v6: i64; // stack - 0xc0 | x8
  let mut v7: i64; // stack - 0x68 | x1 | x8
  let mut v8: *mut i64; // stack - 0x130 | x0 | x21 | x8
  let mut v9: [*mut i64; 2]; // stack - 0x110 | x8
  let mut v10: *mut i64; // stack - 0x60 | stack - 0xf0 | x0 | x22 | x8
  let mut v11: *mut i64; // stack - 0xf0 | x0 | x21 | x8
  let mut v12: *mut i64; // stack - 0x60 | x0 | x22
  let mut v13: i64; // stack - 0x118 | stack - 0xf8 | x1 | x25 | x9
  let mut v14: [u8; 16]; // x1:x0
  let mut v15: i64; // q0 | ram 0x106fe7208 | stack - 0x138 | x1
  let mut v16: [u8; 16]; // q0 | ram 0x10776b700 | stack - 0x128 | x8
  let mut v17: i64; // stack - 0x118 | x1 | x25
  let mut v18: u64; // stack - 0x100 | x8
  let mut v19: i64; // stack - 0x68 | stack - 0xf8 | x1 | x8
  let mut v20: i64; // stack - 0x58 | stack - 0xe8 | x9
  let mut v21: [u8; 16]; // q1 | stack - 0xd0
  let mut v22: u64; // stack - 0xb8 | x1
  let mut v23: u64; // stack - 0xb0 | x2
  let mut v24: u64; // stack - 0xa8 | x0
  let mut v25: u64; // d0 | stack - 0xa0
  let mut v26: u64; // q0 | stack - 0x98
  let mut v27: u64; // stack - 0x70 | x8
  let mut v28: *mut i64; // stack - 0x60 | x22 | x9
  let mut v29: i64; // stack - 0x58 | x8 | x9
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(v4);
  v1 = v4._0_8_;
  v2 = v4._8_8_;
  if v4._0_8_ == 0 {
    *(&mut a0[8] as *mut u64) = v4._8_8_;
    *a0 = 1;
    return;
  }
  v4._0_16_ = *((a2 as i64 + 0x70) as *mut [u8; 16]);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
  if v11 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v11 = v4._0_8_;
  v11[1] = v4._8_8_;
  v13 = *((a2 as i64 + 0xa8) as *mut i64);
  v25 = *((a2 as i64 + 0x70) as *mut u64);
  v26 = *((a2 as i64 + 0x78) as *mut u64);
  v4._0_16_ = *((a2 as i64 + 0x30) as *mut [u8; 16]);
  v21._0_16_ = *((a2 as i64 + 0x40) as *mut [u8; 16]);
  __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v5,a2 as i64 + 0x80);
  (*(**((a2 as i64 + 0x50) as *mut *mut u64) as *mut *const ()))(&mut v6,a2 as i64 + 0x68,*((a2 as i64 + 0x58) as *mut u64),*((a2 as i64 + 0x60) as *mut u64));
  v7 = 0;
  v28 = 0x1 as *mut i64;
  v29 = 0;
  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v7,0,1,1,1);
  *((v28 as i64 + v29) as *mut u8) = 0x91;
  v29 += 1;
  v12 = __RINvXs_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v4,&mut v7) as *mut i64;
  if v12 != core::ptr::null_mut__ { // branch-flip
    if v7 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v7,1);
    }
// label_102f74720:
    *(&mut a0[8] as *mut *mut i64) = v12;
    *a0 = 1;
    v13 = 0x10;
  }
  else {
    v12 = v28;
    if v7 == -1 {
      /* kuna: unstructured goto to label_102f74720 */ panic!("kuna: unstructured goto to label_102f74720");
    }
    v3 = dat_106fe7200;
    v15 = dat_106fe7208;
    v8 = v11;
    v16._0_16_ = dat_10776b700;
    v18 = 4;
    v19 = v7;
    v10 = v28;
    v20 = v29;
    v17 = v13;
    v14 = (**((v2 + 0x40) as *mut *mut *const ()))(v1,_UPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x7b,&mut v3,3);
    if SUB168(v14,0) & 1 == 0 {
      if 3 <= v3 {
        if (v3 != 3 && (v15 == -1)) {
          v13 = *v8;
          *v8 = v13 + -1;
          if v13 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
          }
        }
        else if v15 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v15,1);
        }
      }
      if 3 <= (v16._8_8_ as u64) {
        if (v16._8_8_ != 3 && (v17 == -1)) {
          v13 = *v9[0];
          *v9[0] = v13 + -1;
          if v13 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v9);
          }
        }
        else if v17 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9[0],v17,1);
        }
      }
      if 3 <= v18 {
        if (v18 != 3 && (v19 == -1)) {
          v13 = *v10;
          *v10 = v13 + -1;
          if v13 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v10);
          }
        }
        else if v19 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v19,1);
        }
      }
      if 2 <= v27 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[0],v27 << 5,8);
      }
      (**((v6 + 0x20) as *mut *mut *const ()))(v24,v22,v23);
      a0[1] = SUB168(v14,8) != 0;
      *a0 = 0;
      return;
    }
    *(&mut a0[8] as *mut i64) = SUB168(v14,8);
    *a0 = 1;
    if 3 <= v3 {
      if (v3 != 3 && (v15 == -1)) {
        v13 = *v8;
        *v8 = v13 + -1;
        if v13 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
        }
      }
      else if v15 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v15,1);
      }
    }
    if 3 <= (v16._8_8_ as u64) {
      if (v16._8_8_ != 3 && (v17 == -1)) {
        v13 = *v9[0];
        *v9[0] = v13 + -1;
        if v13 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v9);
        }
      }
      else if v17 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9[0],v17,1);
      }
    }
    if v18 <= 2 {
      /* kuna: unstructured goto to label_102f7473c */ panic!("kuna: unstructured goto to label_102f7473c");
    }
    if (v18 != 3 && (v19 == -1)) {
      v13 = *v10;
      *v10 = v13 + -1;
      if v13 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v10);
      }
      /* kuna: unstructured goto to label_102f7473c */ panic!("kuna: unstructured goto to label_102f7473c");
    }
    if v19 == 0 {
      /* kuna: unstructured goto to label_102f7473c */ panic!("kuna: unstructured goto to label_102f7473c");
    }
    v11 = v10;
    v13 = v19;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v13,1);
// label_102f7473c:
  if 2 <= v27 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[0],v27 << 5,8);
  }
  (**((v6 + 0x20) as *mut *mut *const ()))(v24,v22,v23);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f749b8; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage27initialize_worktree_storage
// Demangled: worktree_mount::worktree_storage::initialize_worktree_storage
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage27initialize_worktree_storage(mut a0: u64, mut a1: u64) -> *mut i64
{
  let mut v1: [u8; 16]; // q1 | stack - 0x128 | stack - 0x12f | stack - 0x130 | stack - 0x1af | stack - 0x1b0 | stack - 0x1b7 | stack - 0x1b8
  let mut v2: [u8; 16]; // q1 | stack - 0x128 | stack - 0x12f | stack - 0x130 | stack - 0x1af | stack - 0x1b0 | stack - 0x1b7 | stack - 0x1b8
  let mut v3: *mut i64; // stack - 0x1c8 | x22
  let mut v4: i64; // stack - 0xa7 | x10
  let mut v5: [u8; 16]; // q0 | stack - 0x124 | stack - 0x128 | stack - 0x138 | stack - 0x1b8 | stack - 0x1f0 | stack - 0xb0 | x1:x0 | x9
  let mut v6: [u8; 8]; // q0 | stack - 0x128 | stack - 0x250 | x9
  let mut v7: i64; // stack - 0x9f | x9
  let mut v8: [u8; 16]; // q1 | stack - 0x128 | stack - 0x94
  let mut v9: [u8; 12]; // tmp
  let mut v10: u32; // stack - 0x1c4 | w22
  let mut v11: u8; // stack - 0x138 | w8
  let mut v12: [u8; 7]; // stack - 0x137 | stack - 0xa7
  let mut v13: u8; // stack - 0x128 | stack - 0x98
  let mut v14: u32; // stack - 0x124 | stack - 0x94 | w11
  let mut v15: u8; // stack - 0x140 | stack - 0x188 | w8
  let mut v16: i32; // stack - 0x1c8 | w8
  let mut v17: i64; // d0 | stack - 0x220 | stack - 0x260 | w8 | x8
  let mut v18: u8; // stack - 0x1f0 | w8
  let mut v19: [u8; 16]; // q0 | stack - 0x230 | stack - 0x270
  let mut v20: [u8; 16]; // q0 | stack - 0x230 | stack - 0x90 | x0 | x1 | x24 | x28
  let mut v21: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x1e8 | stack - 0x1f8 | stack - 0x208 | stack - 0x210 | x19 | x22 | x23 | x26 | x28 | x8
  let mut v22: u8; // stack - 0x128 | stack - 0x1b0
  let mut v23: *mut i64; // stack - 0xb0 | x22 | x24 | x28
  let mut v24: [u8; 16]; // q0 | stack - 0x1ec | stack - 0x230 | stack - 0x270 | stack - 0x90
  let mut v25: *mut i64; // stack - 0x124 | stack - 0x248 | w9 | x8
  let mut v26: u8; // stack - 0x100 | stack - 0x140 | stack - 0x188
  let mut v27: u8; // stack - 0x150 | stack - 0xc8
  let mut v28: u8; // stack - 0x120 | stack - 0x1a8
  let mut v29: bool; // tmpzr | zr
  let mut v30: *mut i64; // x0 | x19 | x24
  let mut v31: *mut i64; // stack - 0x140 | stack - 0x1c8 | stack - 0x1f8 | stack - 0x228 | stack - 0x230 | stack - 0x258 | stack - 0x288 | stack - 0xb0 | x0 | x1 | x10 | x19 | x22 | x23 | x24 | x26 | x27 | x8
  let mut v32: *mut i64; // stack - 0x1c0 | stack - 0x1e8 | stack - 0x208 | stack - 0x210 | stack - 0x218 | stack - 0x278 | stack - 0x288 | x0 | x10 | x19 | x22 | x23 | x26 | x28 | x8 | x9
  let mut v33: *mut i64; // stack - 0x1e8 | stack - 0xb0 | x0 | x23 | x24 | x28
  let mut v34: i64; // d0 | stack - 0x140 | stack - 0x1f0 | stack - 0x250 | stack - 0x90 | x1 | x27 | x28 | x8 | x9
  let mut v35: *mut *const (); // pc | stack - 0x278 | x22 | x27 | x9
  let mut v36: i64; // x0 | x20 | x9
  let mut v37: u64; // stack - 0x138 | x11
  let mut v38: i64; // stack - 0x128 | stack - 0x280 | x19 | x25 | x9
  let mut v39: *mut i64; // stack - 0x1f8 | stack - 0x208 | stack - 0x218 | stack - 0x228 | stack - 0x278 | stack - 0x288 | x10 | x22 | x23 | x26 | x27 | x28 | x8 | x9
  let mut v40: *mut [u8; 16]; // x25
  let mut v41: u64; // d1 | stack - 0xa0
  let mut v42: *mut i64; // q0 | stack - 0x228 | stack - 0x230 | stack - 0x258 | x19 | x24
  let mut v43: u64; // stack - 0x240 | x9
  let mut v44: i64; // stack - 0x220 | stack - 0x260 | x8
  let mut v45: *mut i64; // stack - 0x218 | stack - 0x278 | stack - 0x288 | x10 | x22 | x23 | x9
  let mut v46: i64; // d1 | stack - 0x1c8 | stack - 0x200 | x8
  let mut v47: *mut i64; // q1 | stack - 0x1d0 | stack - 0x1f8 | x22 | x26
  let mut v48: u8; // stack - 0x1ef
  let mut v49: u16; // stack - 0x1ee
  let mut v50: u32; // stack - 0x1ec
  let mut v51: *mut i64; // stack - 0x1e8 | x23
  let mut v52: u32; // stack - 0x1e0
  let mut v53: u32; // stack - 0x1dc
  let mut v54: u32; // stack - 0x1d8
  let mut v55: u32; // stack - 0x1d4 | stack - 0x244 | w9
  let mut v56: *mut i64; // q1 | stack - 0x1d0 | stack - 0x1f8
  let mut v57: u32; // stack - 0x1c4 | w22
  let mut v58: u8; // stack - 0x138 | stack - 0x1c0 | w11 | w8
  let mut v59: [u8; 7]; // stack - 0x137 | stack - 0x1bf
  let mut v60: u8; // stack - 0x130 | stack - 0x1b8
  let mut v61: [u8; 7]; // stack - 0x12f | stack - 0x1b7
  let mut v62: [u8; 7]; // stack - 0x1af
  let mut v63: [u8; 7]; // stack - 0x11f | stack - 0x1a7
  let mut v64: u8; // stack - 0x118 | stack - 0x1a0
  let mut v65: [u8; 7]; // stack - 0x117 | stack - 0x19f
  let mut v66: u8; // stack - 0x110 | stack - 0x198
  let mut v67: [u8; 7]; // stack - 0x10f | stack - 0x197
  let mut v68: u8; // stack - 0x108 | stack - 0x190
  let mut v69: [u8; 7]; // stack - 0x107 | stack - 0x18f
  let mut v70: [u8; 7]; // stack - 0x187 | stack - 0xff
  let mut v71: u8; // stack - 0x138 | stack - 0x180 | stack - 0xf8
  let mut v72: [u8; 7]; // stack - 0x137 | stack - 0x17f | stack - 0xf7
  let mut v73: u8; // stack - 0x178 | stack - 0xf0
  let mut v74: [u8; 7]; // stack - 0x177 | stack - 0xef
  let mut v75: u8; // stack - 0x170 | stack - 0xe8
  let mut v76: [u8; 7]; // stack - 0x16f | stack - 0xe7
  let mut v77: u8; // stack - 0x168 | stack - 0xe0
  let mut v78: [u8; 7]; // stack - 0x167 | stack - 0xdf
  let mut v79: u8; // stack - 0x160 | stack - 0xd8
  let mut v80: [u8; 7]; // stack - 0x15f | stack - 0xd7
  let mut v81: u8; // stack - 0x158 | stack - 0xd0
  let mut v82: [u8; 7]; // stack - 0x157 | stack - 0xcf
  let mut v83: [u8; 7]; // stack - 0x14f | stack - 0xc7
  let mut v84: u64; // q0 | stack - 0x148 | stack - 0xc0
  let mut v85: u8; // stack - 0x13f | w8
  let mut v86: [u8; 6]; // stack - 0x13e
  let mut v87: u8; // stack - 0x138 | stack - 0x180 | stack - 0x1c0 | w11 | w8
  let mut v88: [u8; 7]; // stack - 0x137 | stack - 0x17f | stack - 0x1bf | stack - 0xa7
  let mut v89: u8; // stack - 0x130 | stack - 0x1b8 | stack - 0xa0 | stack - 0xa8
  let mut v90: [u8; 7]; // stack - 0x12f | stack - 0x1b7 | stack - 0x9f | stack - 0xa7
  let mut v91: u32; // stack - 0x128 | stack - 0x98
  let mut v92: u32; // stack - 0x124 | stack - 0x94 | w11
  let mut v93: u8; // stack - 0x120 | stack - 0x1a8 | stack - 0x1b0
  let mut v94: [u8; 7]; // stack - 0x11f | stack - 0x1a7 | stack - 0x1af
  let mut v95: u8; // stack - 0x118 | stack - 0x1a0
  let mut v96: [u8; 7]; // stack - 0x117 | stack - 0x19f
  let mut v97: u8; // stack - 0x110 | stack - 0x198
  let mut v98: [u8; 7]; // stack - 0x10f | stack - 0x197
  let mut v99: u8; // stack - 0x108 | stack - 0x190
  let mut v100: [u8; 7]; // stack - 0x107 | stack - 0x18f
  let mut v101: u8; // stack - 0x100 | stack - 0x188
  let mut v102: [u8; 7]; // stack - 0x187 | stack - 0xff
  let mut v103: u8; // stack - 0x180 | stack - 0xf8
  let mut v104: [u8; 7]; // stack - 0x17f | stack - 0xf7
  let mut v105: u8; // stack - 0x178 | stack - 0xf0
  let mut v106: [u8; 7]; // stack - 0x177 | stack - 0xef
  let mut v107: u8; // stack - 0x170 | stack - 0xe8
  let mut v108: [u8; 7]; // stack - 0x16f | stack - 0xe7
  let mut v109: u8; // stack - 0x168 | stack - 0xe0
  let mut v110: [u8; 7]; // stack - 0x167 | stack - 0xdf
  let mut v111: u8; // stack - 0x160 | stack - 0xd8
  let mut v112: [u8; 7]; // stack - 0x15f | stack - 0xd7
  let mut v113: u8; // stack - 0x158 | stack - 0xd0
  let mut v114: [u8; 7]; // stack - 0x157 | stack - 0xcf
  let mut v115: u8; // stack - 0xc8
  let mut v116: [u8; 7]; // stack - 0xc7
  let mut v117: u64; // q0 | stack - 0xc0
  let mut v118: u8; // stack - 0x130 | stack - 0x138 | stack - 0xa8 | w8
  let mut v119: [u8; 7]; // stack - 0x12f | stack - 0x137 | stack - 0xa7
  let mut v120: u8; // stack - 0x130 | stack - 0xa0
  let mut v121: [u8; 7]; // stack - 0x12f | stack - 0x9f
  let mut v122: u32; // stack - 0x128 | stack - 0x98
  let mut v123: u32; // stack - 0x124 | stack - 0x94 | w11
  let mut v124: u64; // stack - 0x80
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction3sql(&mut v15);
  v36 = CONCAT62(v86,CONCAT11(v85,v15));
  if v36 == 0 {
    return CONCAT71(v88,v87) as *mut i64;
  }
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v16,v36,CONCAT71(v88,v87) as *mut i64,_worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x1d);
  if v16 == 1 {
    return CONCAT71(v59,v58) as *mut i64;
  }
  v10 = v57;
  v30 = __RNvCs22YO9kUvf1T_14worktree_mount23initialize_mount_tables(a0) as *mut i64;
  if v30 != core::ptr::null_mut__ {
    return v30;
  }
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&mut v15,a0);
  v36 = CONCAT62(v86,CONCAT11(v85,v15));
  v30 = CONCAT71(v88,v87) as *mut i64;
  if v36 == 0 {
    return v30;
  }
  v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22ensure_identity_tables(v36,v30) as *mut i64;
  if v31 != core::ptr::null_mut__ {
    return v31;
  }
  if 3 <= v10 { // branch-flip
    v38 = v30[7];
    __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_shared_worktreesapp_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x14);
    if v15 & 1 == 0 {
      if v85 & 1 == 0 {
        __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
        if v15 == 1 {
          return CONCAT71(v88,v87) as *mut i64;
        }
        if v85 & 1 == 0 {
          __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
          if v15 == 1 {
            return CONCAT71(v88,v87) as *mut i64;
          }
          if v85 != 1 {
            return core::ptr::null_mut__;
          }
        }
      }
      return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_legacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x53) as *mut i64; // tail-call
    }
  }
  else {
    v38 = v30[7];
    __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
    if v15 & 1 == 0 {
      if v85 == 1 {
        (*(v30[4] as *mut *const ()))(&mut v15,v36,_SELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x4f,8,0);
        v46 = CONCAT62(v86,CONCAT11(v85,v15));
        v21._8_8_ = CONCAT71(v88,v87) as *mut i64;
        if v46 == -1 {
          return v21._8_8_;
        }
        v34 = CONCAT71(v90,v89);
        v5._8_4_ = v91;
        v5._0_8_ = v34;
        v5._12_4_ = v92;
        v62 = SUB167(v5._0_16_,9);
        v22 = v91 as u8;
        v61 = v90;
        v60 = v89;
        v63 = v94;
        v28 = v93;
        v57 = ((v86 as [u8; 6]) >> 0x10) as u32;
        v16 = v46 as i32;
        v59 = v88;
        v58 = v87;
        v31 = &mut v21._8_8_[v34 * 5];
        v21._0_8_ = v21._8_8_ as u64;
        v47 = v31;
        if v34 != 0 {
          v40 = (&mut v17 as u64 | 4) as *mut [u8; 16];
          v32 = v21._8_8_;
          loop {
            v39 = &mut v32[5];
            v34 = *v32;
            v5._0_16_ = *(&mut v32[1] as *mut [u8; 16]);
            v41 = *(*(&mut v32[3] as *mut [u8; 12]) as *mut u64);
            v9 = *(&mut v32[3] as *mut [u8; 12]);
            v119 = SUB167(v5._0_16_,9);
            v118 = SUB161(v5._0_16_,8);
            v23 = SUB168(v5._0_16_,0);
            v121 = ((v41 as u64) >> 8) as [u8; 7];
            v120 = v41 as u8;
            v123 = ((v32[4] as u64) >> 0x20) as u32;
            v122 = v32[4] as u32;
            if v34 == -1 {
              /* kuna: unstructured goto to label_102f74da0 */ panic!("kuna: unstructured goto to label_102f74da0");
            }
            v86 = ((v34 as u64) >> 0x10) as [u8; 6];
            v85 = ((v34 as u64) >> 8) as u8;
            v15 = v34 as u8;
            v8._12_4_ = v123;
            v8._0_12_ = v9;
            v88 = SUB167(v5._0_16_,1);
            v87 = SUB161(v5._0_16_,0);
            v94 = SUB167(v8._0_16_,9);
            v93 = SUB121(v9,8);
            v92 = SUB124(v9,4);
            v91 = SUB124(v9,0);
            v89 = v118;
            v90 = v119;
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v18,&mut v15,_history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,10);
            v33 = v51;
            v34 = CONCAT44(v50,CONCAT22(v49,CONCAT11(v48,v18)));
            v32 = v51;
            if v34 == -1 {
              /* kuna: unstructured goto to label_102f74d60 */ panic!("kuna: unstructured goto to label_102f74d60");
            }
            __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&mut v17,v51,CONCAT44(v53,v52));
            if v17 as i32 != -1 {
// label_102f75790:
              v21._8_8_ = v39;
              v24._0_16_ = *v40;
              v54 = SUB164(v6._0_16_,8);
              v53 = SUB164(v6._0_16_,4);
              v52 = SUB164(v24._0_16_,0xc);
              v51 = SUB168(v24._0_16_,4);
              v50 = SUB164(v24._0_16_,0);
              v55 = v25._4_4_;
              v49 = ((v17 as u64) >> 0x10) as u16;
              v48 = ((v17 as u64) >> 8) as u8;
              v18 = v17 as u8;
              v32 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsghpBqRFaYSg_4uuid5error5ErrorE4fromCs22YO9kUvf1T_14worktree_mount(&mut v18) as *mut i64;
// label_102f757dc:
              if v34 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
              }
              /* kuna: unstructured goto to label_102f74d64 */ panic!("kuna: unstructured goto to label_102f74d64");
            }
            v19._0_16_ = *v40;
            v24._0_16_ = v19._0_16_;
            if v34 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
            }
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v18,&mut v15,0x107e6ba9c as *mut u8,0xd);
            v33 = v51;
            v34 = CONCAT44(v50,CONCAT22(v49,CONCAT11(v48,v18)));
            v32 = v51;
            if v34 == -1 {
              /* kuna: unstructured goto to label_102f74d60 */ panic!("kuna: unstructured goto to label_102f74d60");
            }
            __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&mut v17,v51,CONCAT44(v53,v52));
            if v17 as i32 != -1 {
              /* kuna: unstructured goto to label_102f75790 */ panic!("kuna: unstructured goto to label_102f75790");
            }
            v24._0_16_ = *v40;
            v20._0_16_ = v24._0_16_;
            if v34 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
            }
            v32 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(v36,v30,v19,v20) as *mut i64;
            if v32 != core::ptr::null_mut__ {
// label_102f74d60:
              v21._8_8_ = v39;
// label_102f74d64:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&mut v15);
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v21);
              v36 = *(CONCAT71(v62,v22) as *mut i64) + -1;
              *(CONCAT71(v62,v22) as *mut i64) = v36;
              if v36 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v22);
                return v32;
              }
              return v32;
            }
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs22YO9kUvf1T_14worktree_mount(&mut v18,&mut v15,_cloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x11);
            v33 = v51;
            v34 = CONCAT44(v50,CONCAT22(v49,CONCAT11(v48,v18)));
            v32 = v51;
            if v34 == -2 {
              /* kuna: unstructured goto to label_102f74d60 */ panic!("kuna: unstructured goto to label_102f74d60");
            }
            if v34 != -1 {
              __RNvXs12_Csakq3HPjOKnm_10entity_idsNtB6_20OrganizationInviteIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v18,v51,CONCAT44(v53,v52));
              if v18 != 0x1 { // branch-flip
                v32 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18set_cloud_identity(v36,v30,v19,CONCAT44(v53,v52),CONCAT44(v55,v54)) as *mut i64;
                if v32 == core::ptr::null_mut__ {
                  if v34 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                  }
                  /* kuna: unstructured goto to label_102f74bc8 */ panic!("kuna: unstructured goto to label_102f74bc8");
                }
                v21._8_8_ = v39;
              }
              else {
                v21._8_8_ = v39;
                v32 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorE4fromCs22YO9kUvf1T_14worktree_mount(v48) as *mut i64;
              }
              /* kuna: unstructured goto to label_102f757dc */ panic!("kuna: unstructured goto to label_102f757dc");
            }
// label_102f74bc8:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&mut v15);
            v32 = v39;
            if !(v39 != v31) {
              break;
            }
          }
          v39 = v31;
// label_102f74da0:
          v21._8_8_ = v39;
        }
        __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v21);
        v34 = *(CONCAT71(v62,v22) as *mut i64) + -1;
        *(CONCAT71(v62,v22) as *mut i64) = v34;
        if v34 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v22);
        }
      }
      __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
      if v15 & 1 == 0 {
        if v85 == 1 {
          v35 = v30[4] as *mut *const ();
          (*v35)(&mut v15,v36,_SELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x7d,8,0);
          v17 = CONCAT62(v86,CONCAT11(v85,v15));
          v31 = CONCAT71(v88,v87) as *mut i64;
          if v17 == -1 {
            return v31;
          }
          v34 = CONCAT71(v90,v89);
          v6._8_4_ = v91;
          v6._0_8_ = v34;
          v25._4_4_ = v92;
          v43 = CONCAT71(v94,v93);
          v32 = &mut v31[v34 * 5];
          v24._8_8_ = v31 as u64;
          v24._0_8_ = v31 as u64;
          v42 = v31;
          v44 = v17;
          v45 = v32;
          if v34 != 0 {
            loop {
              v39 = &mut v31[5];
              v34 = *v31;
              v21._0_16_ = *(&mut v31[1] as *mut [u8; 16]);
              v46 = v31[3];
              v47 = v31[4] as *mut i64;
              if v34 == -1 {
                /* kuna: unstructured goto to label_102f7512c */ panic!("kuna: unstructured goto to label_102f7512c");
              }
              v50 = ((v34 as u64) >> 0x20) as u32;
              v49 = ((v34 as u64) >> 0x10) as u16;
              v48 = ((v34 as u64) >> 8) as u8;
              v18 = v34 as u8;
              v53 = SUB164(v21._0_16_,0xc);
              v52 = SUB164(v21._0_16_,8);
              v51 = SUB168(v21._0_16_,0);
              v55 = ((v46 as u64) >> 0x20) as u32;
              v54 = v46 as u32;
              v56 = v47;
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v23,&mut v18,0x107e6bb43 as *mut u8,5);
              v33 = v23;
              v31 = CONCAT71(v119,v118) as *mut i64;
              if v23 == 0xffffffffffffffff as *mut i64 {
// label_102f75788:
                v24._8_8_ = v39 as u64;
                /* kuna: unstructured goto to label_102f7585c */ panic!("kuna: unstructured goto to label_102f7585c");
              }
              __RNvYNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22StoredRetainedWorktreeNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedB6_(&mut v15,v31,CONCAT71(v121,v120));
              v3 = CONCAT62(v86,CONCAT11(v85,v15)) as *mut i64;
              if v87 == 2 {
                v24._8_8_ = v39 as u64;
                v30 = v31;
                /* kuna: unstructured goto to label_102f75714 */ panic!("kuna: unstructured goto to label_102f75714");
              }
              v26 = v101;
              v69 = v100;
              v71 = v103;
              v70 = v102;
              v73 = v105;
              v72 = v104;
              v75 = v107;
              v74 = v106;
              v77 = v109;
              v76 = v108;
              v78 = v110;
              v80 = v112;
              v79 = v111;
              v82 = v114;
              v81 = v113;
              v60 = v89;
              v59 = v88;
              v22 = v91 as u8;
              v61 = v90;
              v62 = CONCAT43(v92,v91._1_3_);
              v28 = v93;
              v64 = v95;
              v63 = v94;
              v68 = v99;
              v67 = v98;
              v66 = v97;
              v65 = v96;
              v57 = ((v86 as [u8; 6]) >> 0x10) as u32;
              v16 = v3 as i32;
              v58 = v87;
              if v33 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v33,1);
              }
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v15,&mut v18,_history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,10);
              v34 = CONCAT62(v86,CONCAT11(v85,v15));
              v33 = CONCAT71(v88,v87) as *mut i64;
              v31 = v33;
              if v34 == -1 {
// label_102f756dc:
                v24._8_8_ = v39 as u64;
                /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
              }
              v88 = v72;
              v87 = v71;
              v86 = ((v70 as [u8; 7]) >> 8) as [u8; 6];
              v85 = v70 as u8;
              v15 = v26;
              if (CONCAT71(v90,v89) != 0x10 || (*v33 != CONCAT62(v86,CONCAT71(v70,v26) as i16) || v33[1] != CONCAT71(v72,v71))) {
                v24._8_8_ = v39 as u64;
                if v34 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1); // crossjump-dupe
                }
                /* kuna: unstructured goto to label_102f758fc */ panic!("kuna: unstructured goto to label_102f758fc");
              }
              if v34 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
              }
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v20,&mut v18,_timeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xb);
              v34 = v20._0_8_;
              v33 = v20._8_8_ as *mut i64;
              v31 = v20._8_8_ as *mut i64;
              if v20._0_8_ == -1 {
                /* kuna: unstructured goto to label_102f756dc */ panic!("kuna: unstructured goto to label_102f756dc");
              }
              __RNvYNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCs22YO9kUvf1T_14worktree_mount(&mut v15,v20._8_8_,v124);
              v12 = v88;
              v11 = v87;
              v31 = CONCAT62(v86,CONCAT11(v85,v15)) as *mut i64;
              if v87 == 2 {
                v24._8_8_ = v39 as u64;
                if v34 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                }
                /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
              }
              v14 = v92;
              v13 = v91 as u8;
              v7 = CONCAT17(v91 as u8,v90);
              v4 = CONCAT17(v89,v88);
              v10 = (v91 as u32) >> 8;
              v123 = v92;
              v118 = v87;
              v122 = v91;
              v121 = v90;
              v120 = v89;
              v119 = v88;
              v1._1_7_ = v61;
              v1[0] = v60;
              v1[8] = v22;
              v1._9_7_ = v62;
              v88 = v59;
              v87 = v58;
              v86 = (CONCAT44(v57,v16) >> 0x10) as [u8; 6];
              v85 = ((v16 as u32) >> 8) as u8;
              v15 = v16 as u8;
              v92 = ((v62 as [u8; 7]) >> 0x18) as u32;
              v91 = SUB164(v1._0_16_,8);
              v23 = v31;
              if (CONCAT62(v86,v16 as i16) as *mut i64 != v31 || (v11 != v58)) {
                v24._8_8_ = v39 as u64;
                v89 = v60;
                v90 = v61;
                if v34 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                }
// label_102f758fc:
                v31 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_retained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x2d) as *mut i64;
                /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
              }
              if v11 & 1 != 0 { // branch-flip
                v29 = v4 == CONCAT17(v60,v59) && v7 == CONCAT17(v22,v61);
              }
              else {
                v123._0_1_ = v14 as u8;
                v29 = 0;
                if CONCAT17(v89,v12) == CONCAT17(v60,v59) && CONCAT17(v13,v90) == CONCAT17(v22,v61) {
                  v29 = CONCAT13(v123 as u8,v10 as [u8; 3]) == v62 as i32;
                }
              }
              v89 = v60;
              v90 = v61;
              v123 = v14;
              if v34 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
              }
              if !v29 {
                v24._8_8_ = v39 as u64;
                /* kuna: unstructured goto to label_102f758fc */ panic!("kuna: unstructured goto to label_102f758fc");
              }
              v102 = v70;
              v101 = v26;
              v104 = v72;
              v103 = v71;
              v106 = v74;
              v105 = v73;
              v108 = v76;
              v107 = v75;
              v110 = v78;
              v109 = v77;
              v112 = v80;
              v111 = v79;
              v114 = v82;
              v113 = v81;
              v86 = (CONCAT44(v57,v16) >> 0x10) as [u8; 6];
              v85 = ((v16 as u32) >> 8) as u8;
              v15 = v16 as u8;
              v88 = v59;
              v87 = v58;
              v90 = v61;
              v89 = v60;
              v92 = ((v62 as [u8; 7]) >> 0x18) as u32;
              v91 = CONCAT71(v62,v22) as u32;
              v96 = v65;
              v95 = v64;
              v94 = v63;
              v93 = v28;
              v100 = v69;
              v99 = v68;
              v98 = v67;
              v97 = v66;
              v5._0_16_ = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxECs22YO9kUvf1T_14worktree_mount(&mut v18,_last_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xc);
              v31 = SUB168(v5._0_16_,8);
              if SUB168(v5._0_16_,0) & 1 != 0 {
                /* kuna: unstructured goto to label_102f756dc */ panic!("kuna: unstructured goto to label_102f756dc");
              }
              v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage17migrate_residency(v36,v35,v30[8],&mut v15,v31) as *mut i64;
              if v31 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_102f75788 */ panic!("kuna: unstructured goto to label_102f75788");
              }
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&mut v18);
              v31 = v39;
              if !(v39 != v32) {
                break;
              }
            }
            v39 = v32;
// label_102f7512c:
            v24._8_8_ = v39 as u64;
          }
          __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v24);
          v34 = *v25;
          *v25 = v34 + -1;
          if v34 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v25);
          }
          v5._0_16_ = (*(v30[8] as *mut *const ()))(v36,_DROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x21,8,0);
          if SUB168(v5._0_16_,0) == 1 {
            return SUB168(v5._0_16_,8);
          }
        }
        __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
        if v15 & 1 == 0 {
          if v85 == 1 {
            v5._0_16_ = (*(v30[8] as *mut *const ()))(v36,_DROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x21,8,0);
            if SUB168(v5._0_16_,0) & 1 != 0 {
              return SUB168(v5._0_16_,8);
            }
          }
          __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_shared_worktreesapp_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x14);
          if v15 & 1 == 0 {
            if v85 == 1 {
              v35 = v30[4] as *mut *const ();
              (*v35)(&mut v15,v36,_SELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x73,8,0);
              v17 = CONCAT62(v86,CONCAT11(v85,v15));
              v31 = CONCAT71(v88,v87) as *mut i64;
              if v17 == -1 {
                return v31;
              }
              v34 = CONCAT71(v90,v89);
              v6._8_4_ = v91;
              v6._0_8_ = v34;
              v25._4_4_ = v92;
              v43 = CONCAT71(v94,v93);
              v32 = &mut v31[v34 * 5];
              v24._8_8_ = v31 as u64;
              v24._0_8_ = v31 as u64;
              v42 = v31;
              v44 = v17;
              v45 = v32;
              if v34 != 0 {
                loop {
                  v39 = &mut v31[5];
                  v34 = *v31;
                  v21._0_16_ = *(&mut v31[1] as *mut [u8; 16]);
                  v46 = v31[3];
                  v47 = v31[4] as *mut i64;
                  if v34 == -1 {
                    /* kuna: unstructured goto to label_102f755b8 */ panic!("kuna: unstructured goto to label_102f755b8");
                  }
                  v50 = ((v34 as u64) >> 0x20) as u32;
                  v49 = ((v34 as u64) >> 0x10) as u16;
                  v48 = ((v34 as u64) >> 8) as u8;
                  v18 = v34 as u8;
                  v53 = SUB164(v21._0_16_,0xc);
                  v52 = SUB164(v21._0_16_,8);
                  v51 = SUB168(v21._0_16_,0);
                  v55 = ((v46 as u64) >> 0x20) as u32;
                  v54 = v46 as u32;
                  v56 = v47;
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v23,&mut v18,0x107e6bb43 as *mut u8,5);
                  v33 = v23;
                  v31 = CONCAT71(v119,v118) as *mut i64;
                  if v23 == 0xffffffffffffffff as *mut i64 {
// label_102f75898:
                    v24._8_8_ = v39 as u64;
                    /* kuna: unstructured goto to label_102f7585c */ panic!("kuna: unstructured goto to label_102f7585c");
                  }
                  __RNvYNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage19LegacyRegistryEntryNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedB6_(&mut v15,v31,CONCAT71(v121,v120));
                  v3 = CONCAT62(v86,CONCAT11(v85,v15)) as *mut i64;
                  if v87 == 2 {
                    v24._8_8_ = v39 as u64;
                    v30 = v31;
// label_102f75714:
                    v31 = v3;
                    if v33 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v33,1);
                    }
                    /* kuna: unstructured goto to label_102f7585c */ panic!("kuna: unstructured goto to label_102f7585c");
                  }
                  v73 = v105;
                  v72 = v104;
                  v75 = v107;
                  v74 = v106;
                  v77 = v109;
                  v76 = v108;
                  v79 = v111;
                  v78 = v110;
                  v81 = v113;
                  v80 = v112;
                  v82 = v114;
                  v83 = v116;
                  v27 = v115;
                  v84 = v117;
                  v60 = v89;
                  v59 = v88;
                  v22 = v91 as u8;
                  v61 = v90;
                  v62 = CONCAT43(v92,v91._1_3_);
                  v28 = v93;
                  v64 = v95;
                  v63 = v94;
                  v66 = v97;
                  v65 = v96;
                  v68 = v99;
                  v67 = v98;
                  v71 = v103;
                  v70 = v102;
                  v26 = v101;
                  v69 = v100;
                  v57 = ((v86 as [u8; 6]) >> 0x10) as u32;
                  v16 = v3 as i32;
                  v58 = v87;
                  if v33 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v33,1);
                  }
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v15,&mut v18,_history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,10);
                  v34 = CONCAT62(v86,CONCAT11(v85,v15));
                  v33 = CONCAT71(v88,v87) as *mut i64;
                  v31 = v33;
                  if v34 == -1 {
                    /* kuna: unstructured goto to label_102f7584c */ panic!("kuna: unstructured goto to label_102f7584c");
                  }
                  v88 = v72;
                  v87 = v71;
                  v86 = ((v70 as [u8; 7]) >> 8) as [u8; 6];
                  v85 = v70 as u8;
                  v15 = v26;
                  if (CONCAT71(v90,v89) != 0x10 || (*v33 != CONCAT62(v86,CONCAT71(v70,v26) as i16) || v33[1] != CONCAT71(v72,v71))) {
                    v24._8_8_ = v39 as u64;
                    if v34 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1); // crossjump-dupe
                    }
                    /* kuna: unstructured goto to label_102f75970 */ panic!("kuna: unstructured goto to label_102f75970");
                  }
                  if v34 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                  }
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v20,&mut v18,_timeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xb);
                  v34 = v20._0_8_;
                  v33 = v20._8_8_ as *mut i64;
                  v31 = v20._8_8_ as *mut i64;
                  if v20._0_8_ == -1 {
                    /* kuna: unstructured goto to label_102f7584c */ panic!("kuna: unstructured goto to label_102f7584c");
                  }
                  __RNvYNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCs22YO9kUvf1T_14worktree_mount(&mut v15,v20._8_8_,v124);
                  v12 = v88;
                  v11 = v87;
                  v31 = CONCAT62(v86,CONCAT11(v85,v15)) as *mut i64;
                  if v87 == 2 {
                    v24._8_8_ = v39 as u64;
                    if v34 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                    }
                    /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
                  }
                  v14 = v92;
                  v13 = v91 as u8;
                  v7 = CONCAT17(v91 as u8,v90);
                  v4 = CONCAT17(v89,v88);
                  v10 = (v91 as u32) >> 8;
                  v123 = v92;
                  v118 = v87;
                  v122 = v91;
                  v121 = v90;
                  v120 = v89;
                  v119 = v88;
                  v2._1_7_ = v61;
                  v2[0] = v60;
                  v2[8] = v22;
                  v2._9_7_ = v62;
                  v88 = v59;
                  v87 = v58;
                  v86 = (CONCAT44(v57,v16) >> 0x10) as [u8; 6];
                  v85 = ((v16 as u32) >> 8) as u8;
                  v15 = v16 as u8;
                  v92 = ((v62 as [u8; 7]) >> 0x18) as u32;
                  v91 = SUB164(v2._0_16_,8);
                  v23 = v31;
                  if (CONCAT62(v86,v16 as i16) as *mut i64 != v31 || (v11 != v58)) {
                    v24._8_8_ = v39 as u64;
                    v89 = v60;
                    v90 = v61;
                    if v34 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                    }
// label_102f75970:
                    v31 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_legacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x2b) as *mut i64;
// label_102f75854:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtBG_8worktree8WorktreeEECs22YO9kUvf1T_14worktree_mount(&mut v16);
// label_102f7585c:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&mut v18);
                    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v24);
                    v36 = *v25;
                    *v25 = v36 + -1;
                    if v36 + -1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v25);
                      return v31;
                    }
                    return v31;
                  }
                  if v11 & 1 != 0 { // branch-flip
                    v29 = v4 == CONCAT17(v60,v59) && v7 == CONCAT17(v22,v61);
                  }
                  else {
                    v123._0_1_ = v14 as u8;
                    v29 = 0;
                    if CONCAT17(v89,v12) == CONCAT17(v60,v59) && CONCAT17(v13,v90) == CONCAT17(v22,v61) {
                      v29 = CONCAT13(v123 as u8,v10 as [u8; 3]) == v62 as i32;
                    }
                  }
                  v89 = v60;
                  v90 = v61;
                  v123 = v14;
                  if v34 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                  }
                  if !v29 {
                    v24._8_8_ = v39 as u64;
                    /* kuna: unstructured goto to label_102f75970 */ panic!("kuna: unstructured goto to label_102f75970");
                  }
                  v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(v36,v30,&mut v26,&mut v27) as *mut i64;
                  if v31 != core::ptr::null_mut__ {
// label_102f7584c:
                    v24._8_8_ = v39 as u64;
                    /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
                  }
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs22YO9kUvf1T_14worktree_mount(&mut v15,&mut v18,_cloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x11);
                  v34 = CONCAT62(v86,CONCAT11(v85,v15));
                  v33 = CONCAT71(v88,v87) as *mut i64;
                  v31 = v33;
                  if v34 == -2 {
                    /* kuna: unstructured goto to label_102f7584c */ panic!("kuna: unstructured goto to label_102f7584c");
                  }
                  if v34 != -1 {
                    __RNvXs12_Csakq3HPjOKnm_10entity_idsNtB6_20OrganizationInviteIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v15,v33,CONCAT71(v90,v89));
                    if v15 != 1 { // branch-flip
                      v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18set_cloud_identity(v36,v30,&mut v26,CONCAT71(v90,v89),CONCAT44(v92,v91)) as *mut i64;
                      if v31 == core::ptr::null_mut__ {
                        if v34 != 0 {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                        }
                        /* kuna: unstructured goto to label_102f75548 */ panic!("kuna: unstructured goto to label_102f75548");
                      }
                      v24._8_8_ = v39 as u64;
                    }
                    else {
                      v24._8_8_ = v39 as u64;
                      v31 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorE4fromCs22YO9kUvf1T_14worktree_mount(v85) as *mut i64;
                    }
                    if v34 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                    }
                    /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
                  }
// label_102f75548:
                  v102 = v70;
                  v101 = v26;
                  v104 = v72;
                  v103 = v71;
                  v106 = v74;
                  v105 = v73;
                  v108 = v76;
                  v107 = v75;
                  v110 = v78;
                  v109 = v77;
                  v112 = v80;
                  v111 = v79;
                  v114 = v82;
                  v113 = v81;
                  v86 = (CONCAT44(v57,v16) >> 0x10) as [u8; 6];
                  v85 = ((v16 as u32) >> 8) as u8;
                  v15 = v16 as u8;
                  v88 = v59;
                  v87 = v58;
                  v90 = v61;
                  v89 = v60;
                  v92 = ((v62 as [u8; 7]) >> 0x18) as u32;
                  v91 = CONCAT71(v62,v22) as u32;
                  v96 = v65;
                  v95 = v64;
                  v94 = v63;
                  v93 = v28;
                  v100 = v69;
                  v99 = v68;
                  v98 = v67;
                  v97 = v66;
                  v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage17migrate_residency(v36,v35,v30[8],&mut v15,a1) as *mut i64;
                  if v31 != core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_102f75898 */ panic!("kuna: unstructured goto to label_102f75898");
                  }
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&mut v18);
                  v31 = v39;
                  if !(v39 != v32) {
                    break;
                  }
                }
                v39 = v32;
// label_102f755b8:
                v24._8_8_ = v39 as u64;
              }
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v24);
              v34 = *v25;
              *v25 = v34 + -1;
              if v34 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v25);
              }
              v5._0_16_ = (*(v30[8] as *mut *const ()))(v36,_DROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x1f,8,0);
              if SUB168(v5._0_16_,0) == 1 {
                return SUB168(v5._0_16_,8);
              }
            }
            __RNvCs22YO9kUvf1T_14worktree_mount16load_table_state(&mut v15,v36,v38);
            v31 = CONCAT62(v86,CONCAT11(v85,v15)) as *mut i64;
            if v31 == core::ptr::null_mut__ {
              return CONCAT71(v88,v87) as *mut i64;
            }
            v61 = v90;
            v60 = v89;
            v62 = (CONCAT44(v92,v91) >> 8) as [u8; 7];
            v22 = v91 as u8;
            v63 = v94;
            v28 = v93;
            v65 = v96;
            v64 = v95;
            v67 = v98;
            v66 = v97;
            v69 = v100;
            v68 = v99;
            v57 = ((v86 as [u8; 6]) >> 0x10) as u32;
            v16 = v31 as i32;
            v59 = v88;
            v58 = v87;
            v38 = v31 as i64 + (CONCAT71(v88,v87) as *mut i64) as i64 + 1;
            v34 = *v31;
            v37 = CONCAT17(-(0 <= v34),CONCAT16(-(b'\0' <= (((v34 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v34 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v34 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v34 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v34 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v34 as u64) >> 8) as u8)),-(b'\0' <= (v34 as u8))))))))) & 0x8080808080808080;
            v88 = (v37 >> 8) as [u8; 7];
            v87 = v37 as u8;
            v90 = ((&mut v31[1] as u64) >> 8) as [u8; 7];
            v89 = &mut v31[1] as u8;
            v94 = v62;
            v93 = v22;
            loop {
              loop {
                v92 = ((v38 as u64) >> 0x20) as u32;
                v91 = v38 as u32;
                v5._0_16_ = __RNvXsG_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_4IterNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBM_19WorktreeMountRecordENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextBM_(&mut v15);
                v34 = SUB168(v5._0_16_,8);
                v38 = CONCAT44(v92,v91);
                if SUB168(v5._0_16_,0) == 0 {
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBR_19WorktreeMountRecordEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBR_(&mut v16);
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdbEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v28);
                  return __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta13write_version(v36,v30,_worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x1d,3) as *mut i64;
                }
                if !(*((v34 + 200) as *mut u8) == 0x2) {
                  break;
                }
              }
              v17 = *((v34 + 0x100) as *mut i64);
              v42 = *((v34 + 0x108) as *mut *mut i64);
              v5._0_16_ = *((v34 + 0x138) as *mut [u8; 16]);
              v51 = SUB168(v5._0_16_,8);
              v50 = SUB164(v5._0_16_,4);
              v49 = SUB162(v5._0_16_,2);
              v48 = SUB161(v5._0_16_,1);
              v18 = SUB161(v5._0_16_,0);
              v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(v36,v30,&mut v17,&mut v18) as *mut i64;
              v38 = CONCAT44(v92,v91);
              if !(v31 == core::ptr::null_mut__) {
                break;
              }
            }
            __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBR_19WorktreeMountRecordEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBR_(&mut v16);
            __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdbEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v28);
            return v31;
          }
        }
      }
    }
  }
  return CONCAT71(v88,v87) as *mut i64;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f9d450; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import11history_ids
// Demangled: worktree_mount::legacy_import::history_ids
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import11history_ids(mut a0: *mut u64, mut a1: u64, mut a2: u64) // return-dupe
{
  let mut v1: *mut i64; // tmp
  let mut v2: i64; // ram 0x1099f7590 | x21
  let mut v3: [u8; 16]; // q0 | ram 0x107e6d338 | stack - 0x50 | x1 | x8
  let mut v4: *mut i64; // stack - 0x78 | x11 | x9
  let mut v5: *mut u64; // x8
  let mut v6: *mut i64; // x8
  let mut v7: i64; // x9
  let mut v8: i64; // ram 0x1099f7578 | xzr
  let mut v9: i64; // d0 | ram 0x1099f7588 | stack - 0x50 | tmp_ldxn | x1 | x10 | x8
  let mut v10: [u8; 16]; // x1:x0
  let mut v11: u64; // stack - 0x70 | x12
  let mut v12: *mut i64; // stack - 0x68 | x11
  let mut v13: i64; // stack - 0x60 | x10
  let mut v14: i64; // stack - 0x58 | x8
  
  if dat_1099f7578 != 0 { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(NODE_TYPES,a2,0xffffffff);
  }
  else {
    dat_1099f7578 = 8;
  }
  v2 = dat_1099f7590;
  v7 = dat_1099f7590 * 0x60;
  v9 = dat_1099f7588;
  loop {
    if v7 == 0 {
      if dat_1099f7590 == dat_1099f7580 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(0x1099f7580);
      }
      v5 = (dat_1099f7588 + v2 * 0x60) as *mut u64;
      *v5 = _worktree_mount_store_ as u64;
      v5[1] = 0x14;
      v5[2] = 0x107e6c45d as u64;
      v5[3] = 0x36;
      v5[4] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2R_3ptr8non_null7NonNulluEQINtNtCshxvaOLs88l5_5alloc3vec3VechEEE9call_onceB1y_ as u64;
      v5[5] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRShEE9call_onceB1y_ as u64;
      v5[6] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs1_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2S_3ptr8non_null7NonNulluEEE9call_onceB1y_ as u64;
      v5[7] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs2_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceB1y_ as u64;
      v5[8] = 0xedf2b7455fec3c37;
      v5[9] = 0x2386d91de17b8377;
      v5[10] = 0x40;
      v5[0xb] = 0;
      dat_1099f7590 = v2 + 1;
      break;
    }
    v6 = (v9 + 0x40) as *mut i64;
    v1 = (v9 + 0x48) as *mut i64;
    v9 += 0x60;
    v7 -= 0x60;
    if !(*v1 != 0x2386d91de17b8377 || *v6 != -0x120d48baa013c3c9) {
      break;
    }
  }
  if dat_1099f7578 != 8 { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(NODE_TYPES,0);
  }
  else {
    dat_1099f7578 = v8;
  }
  v3._0_16_ = dat_107e6d338;
  v10 = __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11root_handleNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEB1i_(a1,v3);
  v9 = SUB168(v10,8);
  if SUB168(v10,0) & 1 != 0 {
    *a0 = 0xffffffffffffffff;
    a0[1] = v9;
    return;
  }
  if v9 == 0 {
    *a0 = 0;
    a0[1] = 1;
    a0[2] = 0;
    return;
  }
  v3._0_8_ = v9;
  if *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceCs22YO9kUvf1T_14worktree_mount(0) as *mut i64) != 0 {
    v10 = __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcRootHandle6borrow(v3);
    v6 = *SUB168(v10,0) as *mut i64;
    v4 = *v6 as *mut i64;
    v13 = v4 as i64 + v6[1] + 1;
    v12 = &mut v4[1];
    v9 = *v4;
    v11 = CONCAT17(-(0 <= v9),CONCAT16(-(b'\0' <= (((v9 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v9 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v9 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v9 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v9 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v9 as u64) >> 8) as u8)),-(b'\0' <= (v9 as u8))))))))) & 0x8080808080808080;
    v14 = v6[3];
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2j_10filter_map9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map6ValuesNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtB4t_19WorktreeMountRecordENCNvNtB4t_13legacy_import11history_ids0ENCB5H_s_0EE9from_iterB4t_(a0,&mut v4);
    *SUB168(v10,8) = *SUB168(v10,8) + -1;
    v9 = *(v3._0_8_ as *mut i64);
    *(v3._0_8_ as *mut i64) = v9 + -1;
    LORelease();
    if v9 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(v3);
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transaction_,0x1c,s_1096828d0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f9d6cc; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import14register_types
// Demangled: worktree_mount::legacy_import::register_types
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import14register_types(mut a0: u64, mut a1: u64)
{
  let mut v1: *mut i64; // tmp
  let mut v2: *mut i64; // tmp
  let mut v3: i64; // ram 0x1099f7590 | x20
  let mut v4: *mut u64; // x8
  let mut v5: i64; // x9
  let mut v6: i64; // ram 0x1099f7588 | x10 | x8
  let mut v7: u64; // xzr
  
  if dat_1099f7578 != 0 { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(NODE_TYPES,a1,0xffffffff);
  }
  else {
    dat_1099f7578 = 8;
  }
  v3 = dat_1099f7590;
  v5 = dat_1099f7590 * 0x60;
  v6 = dat_1099f7588;
  loop {
    if v5 == 0 {
      if dat_1099f7590 == dat_1099f7580 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(0x1099f7580);
      }
      v4 = (dat_1099f7588 + v3 * 0x60) as *mut u64;
      *v4 = _worktree_mount_store_ as u64;
      v4[1] = 0x14;
      v4[2] = 0x107e6c45d as u64;
      v4[3] = 0x36;
      v4[4] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2R_3ptr8non_null7NonNulluEQINtNtCshxvaOLs88l5_5alloc3vec3VechEEE9call_onceB1y_ as u64;
      v4[5] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRShEE9call_onceB1y_ as u64;
      v4[6] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs1_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2S_3ptr8non_null7NonNulluEEE9call_onceB1y_ as u64;
      v4[7] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs2_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceB1y_ as u64;
      v4[8] = 0xedf2b7455fec3c37;
      v4[9] = 0x2386d91de17b8377;
      v4[10] = 0x40;
      v4[0xb] = 0;
      dat_1099f7590 = v3 + 1;
      break;
    }
    v1 = (v6 + 0x40) as *mut i64;
    v2 = (v6 + 0x48) as *mut i64;
    v6 += 0x60;
    v5 -= 0x60;
    if !(*v2 != 0x2386d91de17b8377 || *v1 != -0x120d48baa013c3c9) {
      break;
    }
  }
  if dat_1099f7578 != 8 {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(NODE_TYPES,0); // tail-call
    return;
  }
  dat_1099f7578 = v7;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f9d814; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import4load
// Demangled: worktree_mount::legacy_import::load
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import4load(mut a0: *mut u64, mut a1: u64)
{
  let mut v1: [u8; 16]; // q0 | ram 0x107e6d338 | stack - 0x40 | x1 | x8
  let mut v2: u64; // d0 | d3 | ram 0x1096828b0 | stack - 0x60 | stack - 0xa0
  let mut v3: [u64; 4]; // stack - 0x80
  let mut v4: *mut u64; // x20
  let mut v5: i64; // stack - 0x40 | tmp_ldxn | x1 | x22 | x8
  let mut v6: u64; // d0
  let mut v7: u64; // q0
  let mut v8: u64; // d1
  let mut v9: u64; // q1
  let mut v10: [u8; 16]; // x1:x0
  let mut v11: u64; // q0 | q3 | ram 0x1096828b8 | stack - 0x58 | stack - 0x98
  let mut v12: u64; // d1 | d2 | ram 0x1096828c0 | stack - 0x50 | stack - 0x90
  let mut v13: u64; // q1 | q2 | ram 0x1096828c8 | stack - 0x48 | stack - 0x88
  let mut v14: u64; // d0 | d3 | ram 0x1096828b0 | stack - 0x60 | stack - 0xa0
  let mut v15: u64; // q0 | q3 | ram 0x1096828b8 | stack - 0x58 | stack - 0x98
  let mut v16: u64; // d1 | d2 | ram 0x1096828c0 | stack - 0x50 | stack - 0x90
  let mut v17: u64; // q1 | q2 | ram 0x1096828c8 | stack - 0x48 | stack - 0x88
  
  v1._0_16_ = dat_107e6d338;
  v10 = __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11root_handleNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEB1i_(a1,v1);
  v5 = SUB168(v10,8);
  if SUB168(v10,0) & 1 != 0 {
    *a0 = 0;
    a0[1] = v5;
    return;
  }
  if v5 != 0 { // branch-flip
    v1._0_8_ = v5;
    if *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceCs22YO9kUvf1T_14worktree_mount(0) as *mut i64) == 0 {
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transaction_,0x1c,s_1096828d0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v10 = __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcRootHandle6borrow(v1);
    v5 = *SUB168(v10,0);
    __RNvXsb_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBR_19WorktreeMountRecordEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBR_(&mut v2,v5);
    v4 = v3;
    __RNvXsb_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdbEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs22YO9kUvf1T_14worktree_mount(v4,v5 + 0x20);
    *SUB168(v10,8) = *SUB168(v10,8) + -1;
    v5 = *(v1._0_8_ as *mut i64);
    *(v1._0_8_ as *mut i64) = v5 + -1;
    LORelease();
    if v5 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(v1);
    }
  }
  else {
    v4 = 0x1096828b0 as *mut u64;
    v2 = dat_1096828b0;
    v11 = dat_1096828b8;
    v12 = dat_1096828c0;
    v13 = dat_1096828c8;
  }
  v14 = v2;
  v15 = v11;
  v16 = v12;
  v17 = v13;
  v8 = *v4;
  v9 = v4[1];
  v6 = v4[2];
  v7 = v4[3];
  *a0 = v2;
  a0[1] = v11;
  a0[2] = v12;
  a0[3] = v13;
  a0[4] = v8;
  a0[5] = v9;
  a0[6] = v6;
  a0[7] = v7;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f9d928; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import5write
// Demangled: worktree_mount::legacy_import::write
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import5write(mut a0: u64, mut a1: *mut [u8; 16]) -> u64 // return-dupe
{
  let mut v1: u64; // tmp
  let mut v2: *mut i64; // stack - 0xa0 | stack - 0xb0 | x21 | x8
  let mut v3: *mut i64; // stack - 0xa0 | x21
  let mut v4: [u8; 16]; // d0 | q0 | ram 0x107e6d338 | stack - 0x90
  let mut v5: i64; // tmp_ldxn | x1 | x22 | x8
  let mut v6: u64; // x0
  let mut v7: i64; // tmp_ldxn | x1 | x19 | x21 | x8 | x9
  let mut v8: *mut i64; // x20 | x23 | x24
  let mut v9: *mut i64; // x23 | x24
  let mut v10: *mut i64; // x24
  let mut v11: *mut i64; // x24
  let mut v12: u64; // x26 | x8
  let mut v13: i64; // d0
  let mut v14: [u8; 16]; // x1:x0
  let mut v15: u64; // stack - 0x98 | stack - 0xa8 | x20
  let mut v16: u64; // stack - 0x98 | x20
  let mut v17: i64; // d1 | stack - 0x80
  let mut v18: i64; // q1 | stack - 0x78
  let mut v19: [u8; 16]; // q0 | stack - 0x70
  let mut v20: [u8; 16]; // q1 | stack - 0x60
  
  v4._0_16_ = dat_107e6d338;
  __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11ensure_rootNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateNvYB1e_NtNtCs8Mbv00yxnRz_4core7default7Default7defaultEB1i_(&mut v3,a0,v4);
  if v3 == core::ptr::null_mut__ {
    v7 = *(&mut (*a1)[8] as *mut i64);
    if v7 != 0 {
      v5 = *(&mut a1[1][8] as *mut i64);
      if v5 != 0 {
        v8 = *(*a1 as *mut *mut i64);
        v9 = &mut v8[1];
        v13 = *v8;
        v12 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
        loop {
          while v12 == 0 {
            v10 = &mut v9[1];
            v13 = *v9;
            v8 = &mut v8[-0x178];
            v12 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
            v9 = v10;
          }
          v1 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
          v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
          v12 = v12 - 1 & v12;
          v5 -= 1;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&mut v8[-(((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) as i32) as i64 * 0x2f + -0x2f]);
          if !(v5 != 0) {
            break;
          }
        }
      }
      v5 = v7 * 0x179 + 0x181;
      if v5 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(*a1 as *mut i64) + v7 * -0x178 + -0x178,v5,8);
      }
    }
    v7 = *(&mut a1[2][8] as *mut i64);
    if v7 != 0 {
      v12 = v7 * 0x11 & 0xfffffffffffffff8;
      v7 = v12 + v7 + 0x21;
      if v7 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*(a1[2] as *mut i64) - v12) + -0x18,v7,8);
      }
    }
    return v16;
  }
  v2 = v3;
  v15 = v16;
  v4._0_16_ = *a1;
  v17 = *(a1[1] as *mut i64);
  v18 = *(&mut a1[1][8] as *mut i64);
  v19._0_16_ = a1[2];
  v20._0_16_ = a1[3];
  v7 = *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceCs22YO9kUvf1T_14worktree_mount(0) as *mut i64);
  if v7 != 0 {
    if *((v7 + 0x68) as *mut i64) == 0 {
      *((v7 + 0x68) as *mut u64) = 0xffffffffffffffff;
      v5 = *v3;
      *v3 = v5 + 1;
      if 0 <= v5 {
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcRootHandleuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs22YO9kUvf1T_14worktree_mount(v7 + 0x70,v3);
        *((v7 + 0x68) as *mut i64) = *((v7 + 0x68) as *mut i64) + 1;
        v14 = __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcRootHandle10borrow_mut(&mut v2,v7);
        v8 = *SUB168(v14,0) as *mut i64;
        v7 = v8[1];
        if v7 != 0 {
          v5 = v8[3];
          if v5 != 0 {
            v9 = *v8 as *mut i64;
            v10 = &mut v9[1];
            v13 = *v9;
            v12 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
            loop {
              while v12 == 0 {
                v11 = &mut v10[1];
                v13 = *v10;
                v9 = &mut v9[-0x178];
                v12 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
                v10 = v11;
              }
              v1 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
              v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
              v12 = v12 - 1 & v12;
              v5 -= 1;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&mut v9[-(((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) as i32) as i64 * 0x2f + -0x2f]);
              if !(v5 != 0) {
                break;
              }
            }
          }
          v5 = v7 * 0x179 + 0x181;
          if v5 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v8 + v7 * -0x178 + -0x178,v5,8);
          }
        }
        v7 = v8[5];
        if v7 != 0 {
          v12 = v7 * 0x11 & 0xfffffffffffffff8;
          v7 = v12 + v7 + 0x21;
          if v7 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((v8[4] - v12) + -0x18,v7,8);
          }
        }
        *v8 = v4._0_8_;
        v8[1] = v4._8_8_;
        v8[2] = v17;
        v8[3] = v18;
        *(&mut v8[4] as *mut [u8; 16]) = v19._0_16_;
        *(&mut v8[6] as *mut [u8; 16]) = v20._0_16_;
        *SUB168(v14,8) = *SUB168(v14,8) + 1;
        v7 = *v2;
        *v2 = v7 + -1;
        LORelease();
        if v7 != 1 {
          return 0;
        }
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&mut v2);
        return 0;
      }
      v6 = (*(SoftwareBreakpoint(1,0x102f9dc04) as *mut *const ()))(); // jump-as-call, return-dupe
      return v6;
    }
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(s_109683268);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transaction_,0x1c,s_109682900);
  v6 = (*(SoftwareBreakpoint(1,0x102f9dc04) as *mut *const ()))();
  return v6;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102f9dc04; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import6import
// Demangled: worktree_mount::legacy_import::import
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import6import(mut a0: u64, mut a1: u64) -> i64 // return-dupe x2
{
  let mut v1: u64; // stack - 0xf8 | x2 | x8
  let mut v2: u8; // stack - 0xc0 | w19
  let mut v3: i32; // tmp
  let mut v4: [u8; 16]; // q0 | ram 0x107e6d338 | stack - 0xc8 | stack - 0xd0 | x0 | x1 | x20 | x8
  let mut v5: *mut i64; // stack - 0xa8 | stack - 0xf0 | x20 | x21 | x24 | x25 | x9
  let mut v6: *mut i64; // stack - 0x88 | x28
  let mut v7: i64; // stack - 0xb8 | x0
  let mut v8: i64; // d0 | stack - 0xb0 | stack - 0xc8 | x0 | x20
  let mut v9: *mut i64; // stack - 0xa8 | stack - 0xf0 | x0 | x20 | x21 | x24 | x25 | x9
  let mut v10: *mut u64; // x8
  let mut v11: u64; // x8
  let mut v12: i64; // d0 | stack - 0x70 | x23 | x9
  let mut v13: u64; // x19 | x21 | x23 | x24 | x8
  let mut v14: i64; // d0 | ram 0x1099f7588 | stack - 0x100 | stack - 0x90 | stack - 0xd0 | tmp_ldxn | x0 | x1 | x10 | x20 | x21 | x22 | x26 | x8 | x9
  let mut v15: *mut i64; // x25 | x27
  let mut v16: *mut i64; // stack - 0x88 | x25 | x27 | x28
  let mut v17: *mut i64; // x21 | x27
  let mut v18: i64; // ram 0x1099f7578 | xzr
  let mut v19: i64; // d0 | ram 0x1099f7590 | stack - 0x100 | x0 | x19 | x8 | x9
  let mut v20: [u8; 16]; // x1:x0
  let mut v21: u8; // stack - 0xc0 | w19
  let mut v22: i64; // stack - 0xb0 | x20
  let mut v23: i64; // stack - 0xa0 | stack - 0xe0 | x23 | x24 | x9
  let mut v24: i64; // stack - 0x90 | x22 | x26
  let mut v25: i64; // stack - 0x80 | stack - 0xe8 | x26 | x8
  let mut v26: i64; // stack - 0x70 | x23
  
  if dat_1099f7578 != 0 { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(NODE_TYPES,a1,0xffffffff);
  }
  else {
    dat_1099f7578 = 8;
  }
  v19 = dat_1099f7590;
  v12 = dat_1099f7590 * 0x60;
  v14 = dat_1099f7588;
  loop {
    if v12 == 0 {
      if dat_1099f7590 == dat_1099f7580 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(0x1099f7580);
      }
      v10 = (dat_1099f7588 + v19 * 0x60) as *mut u64;
      *v10 = _worktree_mount_store_ as u64;
      v10[1] = 0x14;
      v10[2] = 0x107e6c45d as u64;
      v10[3] = 0x36;
      v10[4] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2R_3ptr8non_null7NonNulluEQINtNtCshxvaOLs88l5_5alloc3vec3VechEEE9call_onceB1y_ as u64;
      v10[5] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRShEE9call_onceB1y_ as u64;
      v10[6] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs1_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2S_3ptr8non_null7NonNulluEEE9call_onceB1y_ as u64;
      v10[7] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEs2_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceB1y_ as u64;
      v10[8] = 0xedf2b7455fec3c37;
      v10[9] = 0x2386d91de17b8377;
      v10[10] = 0x40;
      v10[0xb] = 0;
      dat_1099f7590 = v19 + 1;
      break;
    }
    v9 = (v14 + 0x40) as *mut i64;
    v16 = (v14 + 0x48) as *mut i64;
    v14 += 0x60;
    v12 -= 0x60;
    if !(*v16 != 0x2386d91de17b8377 || *v9 != -0x120d48baa013c3c9) {
      break;
    }
  }
  if dat_1099f7578 != 8 { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(NODE_TYPES,0);
  }
  else {
    dat_1099f7578 = v18;
  }
  v4._0_16_ = dat_107e6d338;
  v20 = __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11root_handleNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateEB1i_(a0,v4);
  v14 = SUB168(v20,8);
  if SUB168(v20,0) & 1 != 0 {
    return v14;
  }
  if v14 == 0 {
    return 0;
  }
  v4._0_8_ = v14;
  if *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceCs22YO9kUvf1T_14worktree_mount(0) as *mut i64) == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transaction_,0x1c,s_1096828d0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v20 = __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcRootHandle6borrow(v4);
  v14 = *SUB168(v20,0);
  __RNvXsb_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBR_19WorktreeMountRecordEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBR_(&mut v5,v14);
  __RNvXsb_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdbEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs22YO9kUvf1T_14worktree_mount(&mut v6,v14 + 0x20);
  *SUB168(v20,8) = *SUB168(v20,8) + -1;
  v14 = *(v4._0_8_ as *mut i64);
  *(v4._0_8_ as *mut i64) = v14 + -1;
  LORelease();
  if v14 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(v4);
  }
  v15 = &mut v5[1];
  v14 = *v5;
  v13 = CONCAT17(-(0 <= v14),CONCAT16(-(b'\0' <= (((v14 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v14 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v14 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v14 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v14 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v14 as u64) >> 8) as u8)),-(b'\0' <= (v14 as u8))))))))) & 0x8080808080808080;
  v9 = v5;
  v14 = v24;
  v16 = v15;
  loop {
    if v14 == 0 {
      v13 = v25 * 0x11 & 0xfffffffffffffff8;
      v19 = v6 as i64 + (0xffffffffffffffe8 - v13);
      v14 = v19;
      if v25 != 0 {
        v14 = v13 + v25 + 0x21;
      }
      v1 = 0;
      if v25 != 0 {
        v1 = 8;
      }
      if v26 == 0 {
        /* kuna: unstructured goto to label_102f9df2c */ panic!("kuna: unstructured goto to label_102f9df2c");
      }
      v12 = *v6;
      v9 = &mut v6[1];
      v13 = CONCAT17(-(0 <= v12),CONCAT16(-(b'\0' <= (((v12 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v12 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v12 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v12 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v12 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v12 as u64) >> 8) as u8)),-(b'\0' <= (v12 as u8))))))))) & 0x8080808080808080;
      v16 = v6;
      v12 = v26;
      /* kuna: unstructured goto to label_102f9deac */ panic!("kuna: unstructured goto to label_102f9deac");
    }
    while v13 == 0 {
      v17 = &mut v16[1];
      v19 = *v16;
      v9 = &mut v9[-0x178];
      v13 = CONCAT17(-(0 <= v19),CONCAT16(-(b'\0' <= (((v19 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v19 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v19 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v19 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v19 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v19 as u64) >> 8) as u8)),-(b'\0' <= (v19 as u8))))))))) & 0x8080808080808080;
      v16 = v17;
    }
    __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(v4,a0);
    v8 = v4._8_8_;
    if v4._0_8_ == 0 {
      break;
    }
    v14 -= 1;
    v11 = (v13 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v13 >> 7 & 0xff00ff00ff00ff) << 8;
    v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
    v3 = ((LZCOUNT(v11 >> 0x20 | v11 << 0x20) as u64) >> 3) as i32;
    v13 = v13 - 1 & v13;
    v8 = __RNvCs22YO9kUvf1T_14worktree_mount15write_mount_row(v4._0_8_,v4._8_8_,&mut v9[-v3 as i64 * 0x2f + -0x2f],&mut v9[-v3 as i64 * 0x2f + -0x29]);
    if !(v8 == 0) {
      break;
    }
  }
  if v23 != 0 {
    v14 = *v5;
    v13 = CONCAT17(-(0 <= v14),CONCAT16(-(b'\0' <= (((v14 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v14 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v14 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v14 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v14 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v14 as u64) >> 8) as u8)),-(b'\0' <= (v14 as u8))))))))) & 0x8080808080808080;
    v9 = v5;
    v14 = v24;
    loop {
      while v13 == 0 {
        v16 = &mut v15[1];
        v19 = *v15;
        v9 = &mut v9[-0x178];
        v13 = CONCAT17(-(0 <= v19),CONCAT16(-(b'\0' <= (((v19 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v19 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v19 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v19 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v19 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v19 as u64) >> 8) as u8)),-(b'\0' <= (v19 as u8))))))))) & 0x8080808080808080;
        v15 = v16;
      }
      v11 = (v13 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v13 >> 7 & 0xff00ff00ff00ff) << 8;
      v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
      v13 = v13 - 1 & v13;
      v14 -= 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&mut v9[-(((LZCOUNT(v11 >> 0x20 | v11 << 0x20) as u64) >> 3) as i32) as i64 * 0x2f + -0x2f]);
      if !(v14 != 0) {
        break;
      }
    }
    v14 = v23 * 0x179 + 0x181;
    if v14 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v5[v23 * -0x2f + -0x2f],v14,8);
    }
  }
  if v25 == 0 {
    return v8;
  }
  v13 = v25 * 0x11 & 0xfffffffffffffff8;
  v14 = v13 + v25 + 0x21;
  if v14 == 0 {
    return v8;
  }
  v9 = (v6 as i64 + (0xffffffffffffffe8 - v13)) as *mut i64;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v14,8); // return-dupe
  return v8;
// label_102f9deac:
  loop {
    while v13 == 0 {
      v17 = &mut v9[1];
      v8 = *v9;
      v16 = &mut v16[-0x11];
      v13 = CONCAT17(-(0 <= v8),CONCAT16(-(b'\0' <= (((v8 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v8 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v8 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v8 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v8 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v8 as u64) >> 8) as u8)),-(b'\0' <= (v8 as u8))))))))) & 0x8080808080808080;
      v9 = v17;
    }
    v11 = (v13 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v13 >> 7 & 0xff00ff00ff00ff) << 8;
    v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
    v11 = (LZCOUNT(v11 >> 0x20 | v11 << 0x20) as u64) >> 3;
    v4._0_16_ = *((v16 as i64 + v11 * -0x11 + -0x11) as *mut [u8; 16]);
    v2 = *((v16 as i64 + v11 * -0x11 + -1) as *mut u8);
    v21 = v2;
    if v2 == 2 {
      break;
    }
    __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&mut v7,a0);
    if v7 == 0 {
      v8 = v22;
// label_102f9e0d0:
      if (v25 != 0 && (v14 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v14,v1);
      }
      if v23 == 0 {
        return v8;
      }
      if v24 != 0 {
        v14 = *v5;
        v13 = CONCAT17(-(0 <= v14),CONCAT16(-(b'\0' <= (((v14 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v14 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v14 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v14 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v14 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v14 as u64) >> 8) as u8)),-(b'\0' <= (v14 as u8))))))))) & 0x8080808080808080;
        v9 = v5;
        v14 = v24;
        loop {
          while v13 == 0 {
            v16 = &mut v15[1];
            v19 = *v15;
            v9 = &mut v9[-0x178];
            v13 = CONCAT17(-(0 <= v19),CONCAT16(-(b'\0' <= (((v19 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v19 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v19 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v19 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v19 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v19 as u64) >> 8) as u8)),-(b'\0' <= (v19 as u8))))))))) & 0x8080808080808080;
            v15 = v16;
          }
          v11 = (v13 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v13 >> 7 & 0xff00ff00ff00ff) << 8;
          v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
          v13 = v13 - 1 & v13;
          v14 -= 1;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&mut v9[-(((LZCOUNT(v11 >> 0x20 | v11 << 0x20) as u64) >> 3) as i32) as i64 * 0x2f + -0x2f]);
          if !(v14 != 0) {
            break;
          }
        }
      }
      v14 = v23 * 0x179 + 0x181;
      if v14 == 0 {
        return v8;
      }
      v9 = &mut v5[v23 * -0x2f + -0x2f];
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v14,8);
      return v8;
    }
    v8 = __RNvCs22YO9kUvf1T_14worktree_mount25write_checkout_preference(v7,v22,v4,v2 & 1);
    if v8 != 0 {
      /* kuna: unstructured goto to label_102f9e0d0 */ panic!("kuna: unstructured goto to label_102f9e0d0");
    }
    v13 = v13 - 1 & v13;
    v12 -= 1;
    if !(v12 != 0) {
      break;
    }
  }
// label_102f9df2c:
  if (v25 != 0 && (v14 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v14,v1);
  }
  if v23 == 0 {
    return 0;
  }
  if v24 != 0 {
    v14 = *v5;
    v13 = CONCAT17(-(0 <= v14),CONCAT16(-(b'\0' <= (((v14 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v14 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v14 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v14 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v14 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v14 as u64) >> 8) as u8)),-(b'\0' <= (v14 as u8))))))))) & 0x8080808080808080;
    v9 = v5;
    v14 = v24;
    loop {
      while v13 == 0 {
        v16 = &mut v15[1];
        v19 = *v15;
        v9 = &mut v9[-0x178];
        v13 = CONCAT17(-(0 <= v19),CONCAT16(-(b'\0' <= (((v19 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v19 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v19 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v19 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v19 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v19 as u64) >> 8) as u8)),-(b'\0' <= (v19 as u8))))))))) & 0x8080808080808080;
        v15 = v16;
      }
      v11 = (v13 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v13 >> 7 & 0xff00ff00ff00ff) << 8;
      v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
      v13 = v13 - 1 & v13;
      v14 -= 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&mut v9[-(((LZCOUNT(v11 >> 0x20 | v11 << 0x20) as u64) >> 3) as i32) as i64 * 0x2f + -0x2f]);
      if !(v14 != 0) {
        break;
      }
    }
  }
  v14 = v23 * 0x179 + 0x181;
  if v14 == 0 {
    return 0;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v5[v23 * -0x2f + -0x2f],v14,8);
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102fcb3a8; symbol: __RNvMs_NtCs22YO9kUvf1T_14worktree_mount13jujutsu_mountNtB4_12JujutsuMount3new
// Demangled: <worktree_mount::jujutsu_mount::JujutsuMount>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs22YO9kUvf1T_14worktree_mount13jujutsu_mountNtB4_12JujutsuMount3new(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: *mut u64)
{
  let mut v1: *mut [u8; 16]; // x0 | x25
  let mut v2: [u8; 16]; // d0 | q0
  let mut v3: u64; // q0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
  if v1 != core::ptr::null_mut__ {
    v2._8_8_ = 1;
    v2._0_8_ = 1;
    *v1 = v2._0_16_;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(a0,a3,a4);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(a0 as i64 + 0x18,a3,a4,__jjEventListener_was_not_inserted_into_the_linked_list__make_sure_you_re_not_polling_EventListener_listener__after_it_has_finisheduser_nameuser_emailsigning_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_,3);
    *((a0 as i64 + 0x50) as *mut u64) = a2;
    *((a0 as i64 + 0x58) as *mut *mut [u8; 16]) = v1;
    *((a0 as i64 + 0x60) as *mut u64) = 0x109685658;
    v3 = a5[1];
    *((a0 as i64 + 0x30) as *mut u64) = *a5;
    *((a0 as i64 + 0x38) as *mut u64) = v3;
    *((a0 as i64 + 0x40) as *mut u64) = a5[2];
    *((a0 as i64 + 0x48) as *mut u64) = a1;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102fcb7e8; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount16refresh_commands
// Demangled: worktree_mount::jujutsu_mount::refresh_commands
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount16refresh_commands(mut a0: *mut i64, mut a1: *mut u64)
{
  let mut v1: [u8; 16]; // q0 | ram 0x107e6e660 | stack - 0xb0
  let mut v2: i64; // stack - 0x90 | x8 | x9
  let mut v3: i64; // d0 | stack - 0xa0 | x10
  let mut v4: i64; // stack - 0x80 | stack - 0x88 | x11
  let mut v5: *mut i64; // stack - 0x68 | x0 | x25
  let mut v6: *mut u64; // x0 | x21
  let mut v7: *mut u64; // x0 | x22
  let mut v8: *mut u16; // x0 | x23
  let mut v9: *mut u32; // x0 | x23 | x24
  let mut v10: *mut u32; // x0 | x24
  let mut v11: *mut u8; // x0
  let mut v12: *mut i64; // stack - 0x68 | x0 | x25
  let mut v13: u64; // d0 | stack - 0xb0
  let mut v14: u64; // q0 | stack - 0xa8
  let mut v15: *mut u64; // q0 | stack - 0x98 | x0 | x21 | x8
  let mut v16: i64; // stack - 0x80 | stack - 0x88 | x11
  let mut v17: u64; // stack - 0x78 | x12
  let mut v18: i64; // stack - 0x70 | x13
  let mut v19: i64; // stack - 0x60 | stack - 0x90 | x9
  let mut v20: *mut u64; // stack - 0x58 | stack - 0x98 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
  if v6 != core::ptr::null_mut__ { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
    if v7 == core::ptr::null_mut__ {
// label_102fcbacc:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
      /* kuna: unstructured goto to label_102fcbad8 */ panic!("kuna: unstructured goto to label_102fcbad8");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1) as *mut u16;
    if v8 == core::ptr::null_mut__ {
// label_102fcbb18:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3);
// label_102fcbb24:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x14); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *(&mut v8[1] as *mut u8) = 0x74;
    *v8 = 0x6967;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u32;
    if v9 == core::ptr::null_mut__ {
// label_102fcbb00:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
// label_102fcbb0c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
      /* kuna: unstructured goto to label_102fcbb18 */ panic!("kuna: unstructured goto to label_102fcbb18");
    }
    *(&mut v9[1] as *mut u8) = 0x68;
    *v9 = 0x63746566;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut i64;
    if v12 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102fcbb0c */ panic!("kuna: unstructured goto to label_102fcbb0c");
    }
    *v12 = 0x65746f6d65722d2d;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u32;
    v1 = dat_107e6e660;
    if v10 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102fcbb00 */ panic!("kuna: unstructured goto to label_102fcbb00");
    }
    *(&mut v10[1] as *mut u8) = 0x6c;
    *v10 = 0x61636f6c;
    *v7 = 3;
    v7[1] = v8 as u64;
    v7[2] = dat_107e6e670;
    v7[3] = dat_107e6e678;
    v7[4] = v9 as u64;
    v7[5] = dat_107e6e680;
    v7[6] = dat_107e6e688;
    v7[7] = v12 as u64;
    *(&mut v7[8] as *mut [u8; 16]) = dat_107e6e660;
    v7[10] = v10 as u64;
    v7[0xb] = 5;
    *v6 = 4;
    v6[1] = v7 as u64;
    v6[2] = 4;
    v3 = 1;
    v15 = v6;
    v2 = 1;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
    if v6 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102fcbacc */ panic!("kuna: unstructured goto to label_102fcbacc");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u64;
    if v7 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102fcbb0c */ panic!("kuna: unstructured goto to label_102fcbb0c");
    }
    *v7 = 0x6b72616d6b6f6f62;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u32;
    if v9 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102fcbb00 */ panic!("kuna: unstructured goto to label_102fcbb00");
    }
    *(&mut v9[1] as *mut u8) = 0x6b;
    *v9 = 0x63617274;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
    if v10 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102fcbb24 */ panic!("kuna: unstructured goto to label_102fcbb24");
    }
    *(&mut v10[1] as *mut u16) = 0x2a3a;
    *v10 = 0x626f6c67;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1) as *mut u8;
    if v11 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x14);
    }
    v11[0x10] = b'o';
    v11[0x11] = b'c';
    v11[0x12] = b'a';
    v11[0x13] = b'l';
    v12 = &mut v2;
    *(v11 as *mut u64) = s_107e6e6c0._1164_8_;
    *(&mut v11[8] as *mut u64) = s_107e6e6c0._1172_8_;
    *v6 = 8;
    v6[1] = v7 as u64;
    v13 = SUB168(v1,0);
    v14 = SUB168(v1,8);
    v6[2] = v13;
    v6[3] = v14;
    v6[4] = v9 as u64;
    v6[5] = dat_106fed540;
    v6[6] = dat_106fed548;
    v6[7] = v10 as u64;
    *(&mut v6[8] as *mut [u8; 16]) = dat_107bba740;
    v6[10] = v11 as u64;
    v6[0xb] = 0x14;
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_3vec3VecNtNtB7_6string6StringEE8grow_oneCs22YO9kUvf1T_14worktree_mount(&mut v3);
    v15[3] = 4;
    v15[4] = v6 as u64;
    v15[5] = 4;
    v4 = a1[1];
    v17 = *a1;
    v18 = v4 + a1[2] * 0x30;
    v2 = 2;
    v19 = 2;
    v16 = v4;
    if (a1[2] as u64) <= ((v3 - 2) as u64) {
      /* kuna: unstructured goto to label_102fcba8c */ panic!("kuna: unstructured goto to label_102fcba8c");
    }
  }
  else {
// label_102fcbad8:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  }
  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v3,2);
  v19 = v2;
// label_102fcba8c:
  v20 = v15;
  v5 = v12;
  __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTNtNtB14_6string6StringB1M_EENCNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount16refresh_commands0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB3n_8for_each4callINtB12_3VecB1M_ENCINvMsj_B12_IB4r_B4q_E14extend_trustedBN_E0E0EB2k_(&mut v4,&mut v5);
  *a0 = v3;
  a0[1] = v15 as i64;
  a0[2] = v2;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102fcbb3c; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount22initialization_command
// Demangled: worktree_mount::jujutsu_mount::initialization_command
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount22initialization_command(mut a0: *mut u64, mut a1: *mut i64)
{
  let mut v1: *mut (); // x21
  let mut v2: *mut (); // x24
  let mut v3: i64; // x27
  let mut v4: *mut u8; // d0 | stack - 0x108 | x8
  let mut v5: *mut u8; // stack - 0xf0
  let mut v6: [u8; 8]; // stack - 0xc8 | w8
  let mut v7: [u8; 16]; // q0 | stack - 0xe0
  let mut v8: *mut *mut u8; // stack - 0x88 | stack - 0xa8 | x8 | x9
  let mut v9: *mut u8; // stack - 0xb0 | stack - 0xc0 | x1 | x20 | x23 | x8 | x9
  let mut v10: *mut *const (); // stack - 0xb8 | x0 | x22
  let mut v11: *mut u8; // stack - 0xb0 | stack - 0xc0 | stack - 0xf8 | x0 | x20 | x23
  let mut v12: *mut u32; // x0 | x21
  let mut v13: *mut u8; // x0 | x22
  let mut v14: *mut u8; // x0 | x23
  let mut v15: *mut u8; // stack - 0xb0 | stack - 0xc0 | stack - 0xf8 | x0 | x1 | x22 | x23 | x24 | x9
  let mut v16: u64; // x2
  let mut v17: *mut u64; // x8
  let mut v18: *mut u8; // stack - 0xb0 | stack - 0xc0 | stack - 0xf8 | x0 | x20 | x22
  let mut v19: *mut *const (); // stack - 0xb8 | x0 | x22
  let mut v20: *mut u64; // q0 | stack - 0x100 | x8
  let mut v21: *mut u8; // stack - 0xf8 | x1 | x20 | x23 | x24 | x8
  let mut v22: u64; // stack - 0xe8
  let mut v23: u64; // stack - 0xd0 | x9
  let mut v24: *mut *const (); // stack - 0xb8 | x0 | x10 | x22
  let mut v25: *mut u8; // stack - 0xb0 | stack - 0xc0 | x20 | x23 | x8
  let mut v26: *mut *const (); // stack - 0xa0
  let mut v27: *mut u8; // stack - 0x98 | stack - 0xc0 | x1 | x8 | x9
  let mut v28: *mut *const (); // stack - 0x90 | stack - 0xb8 | x10
  let mut v29: *mut *mut u8; // stack - 0x88 | stack - 0xa8 | x9
  let mut v30: u64; // stack - 0x80
  let mut v31: *mut u8; // stack - 0x78 | stack - 0xc0 | x1 | x9
  let mut v32: *mut *const (); // stack - 0x70 | stack - 0xb8 | x10
  let mut v33: *mut u8; // stack - 0x68 | stack - 0xb0 | x8
  
  v4 = core::ptr::null_mut__;
  v20 = 0x8 as *mut u64;
  v2 = a1[1] as *mut ();
  v15 = a1[2] as *mut u8;
  v3 = a1[3];
  v1 = a1[4] as *mut ();
  v18 = a1[5] as *mut u8;
  v21 = core::ptr::null_mut__;
  v5 = _user_nameuser_emailsigning_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v22 = 9;
  if *a1 != -1 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut *const ();
    if v19 == core::ptr::null_mut__ {
// label_102fcc060:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
      /* kuna: unstructured goto to label_102fcc06c */ panic!("kuna: unstructured goto to label_102fcc06c");
    }
    *(v19 as *mut u64) = 0x6769666e6f632d2d;
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v4);
    *v20 = 8;
    v20[1] = v19 as u64;
    v20[2] = 8;
    v21 = 0x1 as *mut u8;
    if (v15 as i64) <= -1 {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v19);
      /* kuna: unstructured goto to label_102fcbc04 */ panic!("kuna: unstructured goto to label_102fcbc04");
    }
    if v15 == core::ptr::null_mut__ {
      v19 = 0x1 as *mut *const ();
// label_102fcbc3c:
      v6[0] = 0;
      v8 = &mut v5;
      v26 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
      v27 = v6;
      v28 = __RNvXsd_NtCsaxfp2fnB50Q_4toml5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v9 = v15;
      v24 = v19;
      v25 = v15;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10937afcb,&mut v8);
      if 4 <= v6[0] as u32 - 1 { // branch-flip
        if v6[0] == 0 {
          if v9 != core::ptr::null_mut__ {
            v16 = 1;
            v15 = v9;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v15,v16); // crossjump-dupe
          }
          /* kuna: unstructured goto to label_102fcbccc */ panic!("kuna: unstructured goto to label_102fcbccc");
        }
        if v6[0] == 5 {
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsaxfp2fnB50Q_4toml5value5ValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v9);
          if v9 != core::ptr::null_mut__ {
            v16 = 8;
            v15 = ((v9 as i64) << 5) as *mut u8;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v15,v16);
          }
          /* kuna: unstructured goto to label_102fcbccc */ panic!("kuna: unstructured goto to label_102fcbccc");
        }
        if v9 == core::ptr::null_mut__ {
          v33 = core::ptr::null_mut__;
        }
        else {
          v26 = core::ptr::null_mut__;
          v27 = v9;
          v28 = v24;
          v30 = 0;
          v31 = v9;
          v32 = v24;
          v33 = v25;
        }
        v8 = ((v9 != core::ptr::null_mut__) as u64) as *mut *mut u8;
        v29 = v8;
        __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCsaxfp2fnB50Q_4toml5value5ValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v8);
        if v21 == v4 {
          /* kuna: unstructured goto to label_102fcbcdc */ panic!("kuna: unstructured goto to label_102fcbcdc");
        }
      }
      else {
// label_102fcbccc:
        if v21 == v4 {
// label_102fcbcdc:
          v15 = v21;
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v4);
          v21 = v15;
        }
      }
      *(&mut v20[v21 as i64 * 3] as *mut [u8; 16]) = v7._0_16_;
      *((&mut v20[v21 as i64 * 3] as *mut [u8; 16])[1] as *mut u64) = v23;
      v15 = v21;
      v21 = &mut v21[1];
      /* kuna: unstructured goto to label_102fcbc04 */ panic!("kuna: unstructured goto to label_102fcbc04");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v15,1) as *mut *const ();
    if v19 != core::ptr::null_mut__ {
      memcpy(v19,v2,v15 as u64);
      /* kuna: unstructured goto to label_102fcbc3c */ panic!("kuna: unstructured goto to label_102fcbc3c");
    }
  }
  else {
// label_102fcbc04:
    v22 = 10;
    v5 = _user_emailsigning_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
    if v3 != -1 {
      v22 = 10;
      v5 = _user_emailsigning_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u8;
      if v11 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102fcc060 */ panic!("kuna: unstructured goto to label_102fcc060");
      }
      v15 = v21;
      v11[0] = 0x2d;
      v11[1] = 0x2d;
      v11[2] = 99;
      v11[3] = 0x6f;
      v11[4] = 0x6e;
      v11[5] = 0x66;
      v11[6] = 0x69;
      v11[7] = 0x67;
      if v21 == v4 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v4);
      }
      v17 = &mut v20[v15 as i64 * 3];
      *v17 = 8;
      v17[1] = v11 as u64;
      v17[2] = 8;
      v21 = &mut v15[1];
      if (v18 as i64) <= -1 {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v19);
      }
      if v18 != core::ptr::null_mut__ { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v18,1) as *mut *const ();
        if v10 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v18); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        memcpy(v10,v1,v18 as u64);
      }
      else {
        v10 = 0x1 as *mut *const ();
      }
      v6[0] = 0;
      v8 = &mut v5;
      v26 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
      v27 = v6;
      v28 = __RNvXsd_NtCsaxfp2fnB50Q_4toml5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v9 = v18;
      v24 = v10;
      v25 = v18;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10937afcb,&mut v8);
      if 4 <= v6[0] as u32 - 1 {
        if v6[0] != 0 { // branch-flip
          if v6[0] != 5 { // branch-flip
            if v9 == core::ptr::null_mut__ {
              v33 = core::ptr::null_mut__;
            }
            else {
              v26 = core::ptr::null_mut__;
              v27 = v9;
              v28 = v24;
              v30 = 0;
              v31 = v9;
              v32 = v24;
              v33 = v25;
            }
            v8 = ((v9 != core::ptr::null_mut__) as u64) as *mut *mut u8;
            v29 = v8;
            __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCsaxfp2fnB50Q_4toml5value5ValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v8);
          }
          else {
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsaxfp2fnB50Q_4toml5value5ValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v9);
            if v9 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,(v9 as i64) << 5,8);
            }
          }
        }
        else if v9 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v9,1);
        }
      }
      v18 = v21;
      if v21 == v4 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v4);
      }
      *(&mut v20[v18 as i64 * 3] as *mut [u8; 16]) = v7._0_16_;
      *((&mut v20[v18 as i64 * 3] as *mut [u8; 16])[1] as *mut u64) = v23;
      v21 = &mut v18[1];
      v15 = v11;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1) as *mut u8;
    if v11 != core::ptr::null_mut__ { // branch-flip
      v11[2] = 0x74;
      v11[0] = 0x67;
      v11[1] = 0x69;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
      if v12 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102fcc078 */ panic!("kuna: unstructured goto to label_102fcc078");
      }
      *v12 = 0x74696e69;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut u8;
      if v13 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102fcc084 */ panic!("kuna: unstructured goto to label_102fcc084");
      }
      v13[8] = b't';
      v13[9] = b'e';
      *(v13 as *mut u64) = s_107e6e6c0._1184_8_;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(1,1) as *mut u8;
      if v14 != core::ptr::null_mut__ {
        *v14 = 0x2e;
        if ((v4 as i64 - v21 as i64) as u64) < 4 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v4,v21,4,8,0x18);
        }
        v17 = &mut v20[v21 as i64 * 3];
        *v17 = 3;
        v17[1] = v11 as u64;
        v17[2] = dat_107e60720;
        v17[3] = dat_107e60728;
        v17[4] = v12 as u64;
        v17[5] = dat_107e6e690;
        v17[6] = dat_107e6e698;
        v17[7] = v13 as u64;
        v17[8] = dat_107e6e6a0;
        v17[9] = dat_107e6e6a8;
        v17[10] = v14 as u64;
        v17[0xb] = 1;
        a0[2] = &mut v21[4] as u64;
        *a0 = v4 as u64;
        a0[1] = v20 as u64;
        return;
      }
    }
    else {
// label_102fcc06c:
      v11 = v18;
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3);
// label_102fcc078:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
// label_102fcc084:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,1);
    v18 = v11;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v15);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v18);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102fcc0bc; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount22mirror_config_commands
// Demangled: worktree_mount::jujutsu_mount::mirror_config_commands
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount22mirror_config_commands(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: [u8; 16]; // q0 | ram 0x107397540 | stack - 0x210
  let mut v2: *mut u8; // stack - 0x200
  let mut v3: u64; // stack - 0x1f8
  let mut v4: i64; // stack - 0x1f0 | x10 | x21
  let mut v5: i64; // stack - 0x1e8 | x20
  let mut v6: *mut u8; // stack - 0x1e0
  let mut v7: u64; // stack - 0x1d8
  let mut v8: i64; // stack - 0x1d0 | x10 | x6
  let mut v9: i64; // stack - 0x1c8 | x17
  let mut v10: *mut u8; // stack - 0x1c0
  let mut v11: u64; // stack - 0x1b8
  let mut v12: i64; // stack - 0x1b0 | x10 | x4
  let mut v13: i64; // stack - 0x1a8 | x3
  let mut v14: *mut u8; // stack - 0x1a0
  let mut v15: u64; // stack - 0x198
  let mut v16: i64; // stack - 0x190 | x11 | x2
  let mut v17: i64; // stack - 0x188 | x10
  let mut v18: *mut u8; // stack - 0x180
  let mut v19: u64; // stack - 0x178
  let mut v20: i64; // stack - 0x170 | x11 | x14
  let mut v21: i64; // stack - 0x168 | x13
  let mut v22: *mut u8; // stack - 0x160
  let mut v23: u64; // stack - 0x158
  let mut v24: i64; // stack - 0x150 | x11 | x12
  let mut v25: i64; // stack - 0x148 | x9
  let mut v26: [u8; 16]; // q0 | ram 0x107397540 | stack - 0x140
  let mut v27: *mut u8; // stack - 0x130
  let mut v28: u64; // stack - 0x128
  let mut v29: i64; // stack - 0x120 | x15 | x16
  let mut v30: i64; // stack - 0x118 | x15
  let mut v31: *mut u8; // stack - 0x110
  let mut v32: u64; // stack - 0x108
  let mut v33: i64; // stack - 0x100 | x0 | x5
  let mut v34: i64; // stack - 0xf8 | x12
  let mut v35: *mut u8; // stack - 0xf0
  let mut v36: u64; // stack - 0xe8
  let mut v37: i64; // stack - 0xe0 | x19 | x7
  let mut v38: i64; // stack - 0xd8 | x7
  let mut v39: *mut u8; // stack - 0xd0
  let mut v40: u64; // stack - 0xc8
  let mut v41: i64; // stack - 0xc0 | x22 | x23
  let mut v42: i64; // stack - 0xb8 | x5
  let mut v43: *mut u8; // stack - 0xb0
  let mut v44: u64; // stack - 0xa8
  let mut v45: i64; // stack - 0xa0 | x24
  let mut v46: i64; // stack - 0x98 | x23
  let mut v47: *mut u8; // stack - 0x90
  let mut v48: u64; // stack - 0x88
  let mut v49: i64; // stack - 0x80 | x25 | x26
  let mut v50: i64; // stack - 0x78 | x1
  let mut v51: u64; // stack - 0x70
  let mut v52: u64; // stack - 0x68
  
  v4 = 0;
  if *a0 != -1 {
    v4 = a0[1];
  }
  v5 = a0[2];
  v9 = a0[5];
  v8 = 0;
  if a0[3] != -1 {
    v8 = a0[4];
  }
  v12 = 0;
  if a0[6] != -1 {
    v12 = a0[7];
  }
  v13 = a0[8];
  v17 = a0[0xb];
  v16 = 0;
  if a0[9] != -1 {
    v16 = a0[10];
  }
  v20 = 0;
  if a0[0xc] != -1 {
    v20 = a0[0xd];
  }
  v21 = a0[0xe];
  v25 = a0[0x11];
  v24 = 0;
  if a0[0xf] != -1 {
    v24 = a0[0x10];
  }
  v29 = 0;
  if *a1 != -1 {
    v29 = a1[1];
  }
  v30 = a1[2];
  v34 = a1[5];
  v33 = 0;
  if a1[3] != -1 {
    v33 = a1[4];
  }
  v37 = 0;
  if a1[6] != -1 {
    v37 = a1[7];
  }
  v38 = a1[8];
  v42 = a1[0xb];
  v41 = 0;
  if a1[9] != -1 {
    v41 = a1[10];
  }
  v45 = 0;
  if a1[0xc] != -1 {
    v45 = a1[0xd];
  }
  v46 = a1[0xe];
  v50 = a1[0x11];
  v49 = 0;
  if a1[0xf] != -1 {
    v49 = a1[0x10];
  }
  v51 = 0;
  v52 = 0;
  v1._0_16_ = dat_107397540;
  v2 = _user_nameuser_emailsigning_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v3 = 9;
  v6 = _user_emailsigning_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v7 = 10;
  v10 = s_107e6e6c0;
  v11 = 0x10;
  v14 = _signing_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v15 = 0xf;
  v18 = _signing_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v19 = 0xb;
  v22 = _revset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v23 = 0x18;
  v26._0_16_ = dat_107397540;
  v27 = _user_nameuser_emailsigning_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v28 = 9;
  v31 = _user_emailsigning_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v32 = 10;
  v35 = s_107e6e6c0;
  v36 = 0x10;
  v39 = _signing_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v40 = 0xf;
  v43 = _signing_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v44 = 0xb;
  v47 = _revset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_;
  v48 = 0x18;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecIBS_NtNtB6_6string6StringEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB21_3zip3ZipINtNtNtB25_5array4iter8IntoIterTReINtNtB25_6option6OptionB3L_EEKj6_EB3f_ENCNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount22mirror_config_commands0EE9from_iterB4w_(v1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102fcc268; symbol: __RNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount25remote_bookmarks_to_track
// Demangled: worktree_mount::jujutsu_mount::remote_bookmarks_to_track
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount25remote_bookmarks_to_track(mut a0: u64, mut a1: *mut u64, mut a2: *mut u64)
{
  let mut v1: [u8; 16]; // d1 | q0 | stack - 0x48 | stack - 0x50 | stack - 0xb8 | x9
  let mut v2: u64; // stack - 0xf8 | x9
  let mut v3: i64; // d1 | ram 0x106fe71f0 | stack - 0xe0 | stack - 0xf0 | x8
  let mut v4: u8; // stack - 0x21
  let mut v5: i64; // stack - 0xf0 | x8
  let mut v6: u64; // stack - 0xe8 | x1 | x10
  let mut v7: i64; // q1 | ram 0x106fe71f8 | stack - 0xd8 | stack - 0xf0 | x8
  let mut v8: u64; // stack - 0xd0 | stack - 0xf8 | x9
  let mut v9: i64; // d0 | stack - 0x60 | stack - 0xc8 | x10
  let mut v10: u64; // q0 | stack - 0x58 | stack - 0xc0
  let mut v11: [u8; 16]; // q1 | stack - 0xa8
  let mut v12: u64; // stack - 0x98
  let mut v13: u64; // stack - 0x80
  let mut v14: u64; // d0 | stack - 0x60 | stack - 0xc8
  let mut v15: u64; // q0 | stack - 0x58 | stack - 0xc0
  let mut v16: u64; // stack - 0x50 | x9
  let mut v17: u64; // d1 | stack - 0x48
  let mut v18: u64; // q1 | stack - 0x40
  let mut v19: u64; // stack - 0x38 | x10
  
  v16 = a1[2];
  v9 = *a1;
  v10 = a1[1];
  v17 = *a2;
  v18 = *(*(&mut a2[1] as *mut [u8; 16]) as *mut u64);
  v19 = a2[2];
  v11._0_16_ = *(&mut a2[1] as *mut [u8; 16]);
  v3 = dat_106fe71f0;
  v7 = dat_106fe71f8;
  v8 = 2;
  v1._8_8_ = v17;
  v1._0_8_ = v16;
  v12 = 0xfffffffffffffffe;
  v13 = 0xfffffffffffffffe;
  v14 = v9;
  v15 = v10;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlattenINtNtNtB20_5array4iter8IntoIterINtNtB20_6option6OptionB11_EKj2_EEE9from_iterCs22YO9kUvf1T_14worktree_mount(&mut v2,&mut v3);
  if 2 <= v6 {
    if 0x15 <= v6 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCshxvaOLs88l5_5alloc6string6StringNvYBZ_NtNtB8_3cmp10PartialOrd2ltINtNtB13_3vec3VecBZ_EECs8EAXO0pmA5V_6ignore(v5,v6,&mut v4);
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCshxvaOLs88l5_5alloc6string6StringNvYB1m_NtNtBa_3cmp10PartialOrd2ltECs22YO9kUvf1T_14worktree_mount(v5,v6,1,&mut v4);
    }
  }
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringE8dedup_byNCNvMs4_B5_Bv_5dedup0ECs22YO9kUvf1T_14worktree_mount(&mut v2);
  v9 = v5 + v6 * 0x18;
  v3 = v5;
  v7 = v5;
  v8 = v2;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTNtNtB6_6string6StringB12_EEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB4_9into_iter8IntoIterB12_ENCNvNtCs22YO9kUvf1T_14worktree_mount13jujutsu_mount25remote_bookmarks_to_track0EE9from_iterB3B_(a0,&mut v3);
  return;
}

