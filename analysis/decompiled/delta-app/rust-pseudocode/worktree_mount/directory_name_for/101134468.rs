// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::directory_name_for::<&thread::ThreadId>
// Address: 0x101134468; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forRNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: *mut struct_134)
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
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut a1[2],0x10);
  v8 = (*a1).field_0x0;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  v1 = (*a1).field_0x8;
  v8 = v1 as u64;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  if v1 & 1 == 0 {
    v17 = 0x14;
    v8 = 0x14;
    __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&mut v8,8);
  }
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,(*a1).field_0x9,v17);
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
