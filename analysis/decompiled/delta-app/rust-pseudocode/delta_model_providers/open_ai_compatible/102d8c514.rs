// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_model_providers::open_ai_compatible::derive_opaque_session_id
// Address: 0x102d8c514; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers18open_ai_compatible24derive_opaque_session_id(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: *mut (), mut a4: u64)
{
  let mut v1: u32; // w8
  let mut v2: *mut (); // x21 | x25
  let mut v3: [u8; 16]; // q1 | stack - 0x140 | stack - 0x1c0 | stack - 0x98
  let mut v4: [u8; 16]; // q0 | stack - 0x130 | stack - 0x1d0
  let mut v5: [u64; 8]; // d0 | d1 | d2 | q0 | q1 | stack - 0x118 | stack - 0x150 | stack - 0x158 | stack - 0x160 | stack - 0x168 | stack - 0x170 | stack - 0x178 | stack - 0x180 | stack - 0x188
  let mut v6: [u8; 16]; // q0 | ram 0x107e5f148 | stack - 0x1b0
  let mut v7: [u8; 16]; // d0 | q0 | ram 0x107dc8e10 | stack - 0x118 | stack - 0x120 | stack - 0x188 | stack - 0x190 | x22 | x8
  let mut v8: [u8; 16]; // q1 | stack - 0x140 | stack - 0x1b0 | stack - 0x1c0
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x90 | stack - 0xa0 | stack - 0xa8 | stack - 0xb0 | x0
  let mut v10: u8; // stack - 0xc1 | w8
  let mut v11: *mut u8; // stack - 0xc0 | x24
  let mut v12: u8; // stack - 0x61
  let mut v13: i64; // stack - 0xa8 | x0
  let mut v14: *mut u8; // x1 | x20
  let mut v15: u64; // x2
  let mut v16: u64; // stack - 0x78 | stack - 0xe0 | x21 | x22 | x23 | x8
  let mut v17: i64; // stack - 0x120 | x22
  let mut v18: u64; // x1 | x22 | x23 | x24 | x25
  let mut v19: [u8; 16]; // q1 | ram 0x107e5f158 | stack - 0x1a0
  let mut v20: u64; // d0 | stack - 0x120 | stack - 0x190 | x2 | x8
  let mut v21: u8; // stack - 0x148 | stack - 0xd8 | w22
  let mut v22: [u8; 7]; // stack - 0x147
  let mut v23: [u8; 16]; // q0 | stack - 0x130 | stack - 0x1a0 | stack - 0x1d0
  let mut v24: u64; // d1 | stack - 0x110 | stack - 0x180
  let mut v25: u64; // q1 | stack - 0x108 | stack - 0x178
  let mut v26: u64; // d0 | stack - 0x100 | stack - 0x170
  let mut v27: u64; // q0 | stack - 0x168 | stack - 0xf8
  let mut v28: u64; // d1 | stack - 0x160 | stack - 0xf0
  let mut v29: u64; // q1 | stack - 0x158 | stack - 0xe8
  let mut v30: u64; // d2 | stack - 0x150 | stack - 0x78 | stack - 0xe0 | x21
  let mut v31: u64; // q2 | stack - 0xd8
  let mut v32: *mut *const (); // stack - 0xb8
  let mut v33: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0 | x8
  let mut v34: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0
  let mut v35: u64; // stack - 0x80
  let mut v36: u64; // stack - 0x78 | stack - 0xe0 | x21
  
  v21 = 0;
  v5[6] = 0;
  v5[7] = 0;
  v5[4] = 0;
  v5[5] = 0;
  v5[2] = 0;
  v5[3] = 0;
  v5[0] = 0;
  v5[1] = 0;
  v6._0_16_ = dat_107e5f148;
  v19._0_16_ = dat_107e5f158;
  v20 = 0;
  if 0x40 <= a2 { // branch-flip
    v18 = a2 & 0x3f;
    v20 = a2 >> 6;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,a1);
    memcpy(v5,(a1 as i64 + (a2 & 0x7fffffffffffffc0)) as *mut (),v18);
    v21 = v18 as u8;
    if v18 == 0x3f {
      /* kuna: unstructured goto to label_102d8c634 */ panic!("kuna: unstructured goto to label_102d8c634");
    }
// label_102d8c5a0:
    *((v5 as i64 + v18) as *mut u8) = 0;
    v1 = v18 as i32 + 1;
    v21 = v1 as u8;
    v18 = v1 as u64 & 0xff;
    v15 = 0x40 - v18;
    v16 = a4 - v15;
    if v15 <= a4 {
      v2 = (a3 as i64 + v15) as *mut ();
      memcpy((v5 as i64 + v18) as *mut (),a3,v15);
      v20 += 1;
      __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,v5,1);
      a3 = v2;
      a4 = v16;
      /* kuna: unstructured goto to label_102d8c67c */ panic!("kuna: unstructured goto to label_102d8c67c");
    }
// label_102d8c664:
    memcpy((v5 as i64 + v18) as *mut (),a3,a4);
    v18 += a4;
  }
  else {
    memcpy(v5,a1,a2);
    v21 = a2 as u8;
    v18 = a2;
    if a2 != 0x3f {
      /* kuna: unstructured goto to label_102d8c5a0 */ panic!("kuna: unstructured goto to label_102d8c5a0");
    }
// label_102d8c634:
    v5[7] &= 0xffffffffffffff;
    v20 += 1;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,v5,1);
    v21 = 0;
    if a4 <= 0x3f {
      v18 = 0;
      /* kuna: unstructured goto to label_102d8c664 */ panic!("kuna: unstructured goto to label_102d8c664");
    }
// label_102d8c67c:
    v18 = a4 & 0x3f;
    if a4 >> 6 != 0 {
      v20 += a4 >> 6;
      __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,a3);
    }
    memcpy(v5,(a3 as i64 + (a4 & 0x7fffffffffffffc0)) as *mut (),v18);
  }
  v21 = v18 as u8;
  v7._8_8_ = v5[0];
  v7._0_8_ = v20;
  v24 = v5[1];
  v25 = v5[2];
  v26 = v5[3];
  v27 = v5[4];
  v28 = v5[5];
  v29 = v5[6];
  v30 = v5[7];
  v8._0_16_ = v6._0_16_;
  v23._0_16_ = v19._0_16_;
  v14 = &mut v7[8];
  v18 &= 0xff;
  v16 = v20 << 9 | v18 << 3;
  v16 = (v16 & 0xff00ff00ff00ff00) >> 8 | (v16 & 0xff00ff00ff00ff) << 8;
  v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
  v16 = v16 >> 0x20 | v16 << 0x20;
  v14[v18] = 0x80;
  v31 = CONCAT71(v22,v21);
  if v21 != b'?' {
    bzero(&mut v7[v18 + 9],v18 ^ 0x3f);
    if 7 < v18 ^ 0x38 {
      v30 = v16;
      /* kuna: unstructured goto to label_102d8c758 */ panic!("kuna: unstructured goto to label_102d8c758");
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,v14,1);
  v9._0_16_ = ZEXT816(0);
  v35 = 0;
  v14 = v9;
  v33._0_16_ = v9._0_16_;
  v34._0_16_ = v9._0_16_;
  v36 = v16;
// label_102d8c758:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,v14,1);
  v4 = v23._0_16_;
  v3._0_16_ = v8._0_16_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,1);
  if v13 != 0 {
    v17 = 0;
    v23._0_16_ = NEON_rev32(v4,1);
    v8._0_16_ = NEON_rev32(v3._0_16_,1);
    v9._8_8_ = v13;
    v9._0_8_ = 0x40;
    v3._8_8_ = 0;
    v3._0_8_ = v33._8_8_;
    v33._0_16_ = v3._0_16_ << 0x40;
    v7._0_16_ = dat_107dc8e10;
    loop {
      v10 = v8[v17];
      v17 += 1;
      v7._0_8_ = v17;
      v32 = __RNvXse_NtNtCs8Mbv00yxnRz_4core3fmt3numhNtB7_8LowerHex3fmt;
      v11 = &mut v10;
      if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v9,0x109670ec8,0x107dbc870,&mut v11) != 0 {
        break;
      }
      if v17 == 0x20 {
        *a0 = v9._0_8_;
        a0[1] = v9._8_8_;
        a0[2] = v33._0_8_;
        return;
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_writing_to_a_String_cannot_failmodelsmodel_discovery_response_did_not_contain_a_model_listcontext_windowmax_output_tokenscapabilitiesdefault_levelsupported_reasoning_levelsdefault_reasoning_level_thinking_default_,0x1f,&mut v12,0x109670ca0,0x109670ef8);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x40); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
