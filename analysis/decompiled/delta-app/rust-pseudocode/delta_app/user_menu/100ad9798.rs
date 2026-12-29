// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::user_menu::action_menu_entry
// Address: 0x100ad9798; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app9user_menu17action_menu_entry(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: u32, mut a4: u64, mut a5: *mut (), mut a6: *mut [u8; 16], mut a7: *mut [u8; 16])
{
  let mut v1: u32; // stack - 0x234
  let mut v2: u32; // stack - 0x310
  let mut v3: u64; // d0 | stack - 0x148 | stack - 0x2f0
  let mut v4: u64; // d0 | stack - 0x230
  let mut v5: [*mut i64; 2]; // stack - 0xc8 | x8
  let mut v6: *mut u64; // d0 | d1 | stack - 0x290 | stack - 0xc8 | x0 | x20
  let mut v7: i64; // x9
  let mut v8: [u8; 16]; // q1 | x1:x0
  let mut v9: [u8; 16]; // x1:x0
  let mut v10: u32; // stack - 0x30c
  let mut v11: u64; // q0 | stack - 0x308
  let mut v12: u64; // d1 | stack - 0x300
  let mut v13: u8; // stack - 0x2f8
  let mut v14: [u8; 7]; // stack - 0x2f7
  let mut v15: u64; // d0 | stack - 0x148 | stack - 0x2f0
  let mut v16: u64; // q0 | stack - 0x140 | stack - 0x2e8
  let mut v17: u64; // d1 | stack - 0x138 | stack - 0x2e0 | x9
  let mut v18: u8; // stack - 0x2d8
  let mut v19: [u8; 7]; // stack - 0x2d7
  let mut v20: u64; // d0 | stack - 0x2d0
  let mut v21: u64; // q0 | stack - 0x2c8
  let mut v22: u8; // stack - 0x2c0
  let mut v23: [u8; 7]; // stack - 0x2bf
  let mut v24: u64; // q1 | stack - 0x2b8
  let mut v25: u64; // d0 | stack - 0x2b0
  let mut v26: u8; // stack - 0x2a8
  let mut v27: [u8; 7]; // stack - 0x2a7
  let mut v28: u64; // d1 | stack - 0x2a0
  let mut v29: u64; // q1 | stack - 0x298
  let mut v30: *mut u64; // d0 | stack - 0x290 | x0
  let mut v31: u64; // stack - 0x288
  let mut v32: u64; // stack - 0x280
  let mut v33: u64; // q1 | stack - 0x278
  let mut v34: u64; // stack - 0x270
  let mut v35: u64; // q0 | stack - 0x268
  let mut v36: u64; // stack - 0x260
  let mut v37: u64; // q1 | stack - 0x258
  let mut v38: [u8; 16]; // q0 | stack - 0x170 | stack - 0x250
  let mut v39: u32; // stack - 0x240 | w8
  let mut v40: u16; // stack - 0x23c
  let mut v41: u16; // stack - 0x23a
  let mut v42: u8; // stack - 0x238
  let mut v43: u8; // stack - 0x237
  let mut v44: u16; // stack - 0x236
  let mut v45: u32; // stack - 0x234
  let mut v46: u64; // q0 | stack - 0x228 | stack - 0x308
  let mut v47: u64; // d1 | stack - 0x220 | stack - 0x300
  let mut v48: u64; // q1 | stack - 0x218
  let mut v49: u64; // d0 | stack - 0x148 | stack - 0x210 | stack - 0x2f0
  let mut v50: u64; // q0 | stack - 0x140 | stack - 0x208 | stack - 0x2e8
  let mut v51: u64; // d1 | stack - 0x138 | stack - 0x200 | stack - 0x2e0 | x9
  let mut v52: u64; // q1 | stack - 0x1f8
  let mut v53: u64; // d0 | stack - 0x1f0 | stack - 0x2d0
  let mut v54: u64; // q0 | stack - 0x1e8 | stack - 0x2c8
  let mut v55: u64; // d1 | stack - 0x1e0
  let mut v56: u64; // q1 | stack - 0x1d8 | stack - 0x2b8
  let mut v57: u64; // d0 | stack - 0x1d0 | stack - 0x2b0
  let mut v58: u64; // q0 | stack - 0x1c8
  let mut v59: u64; // d1 | stack - 0x1c0 | stack - 0x2a0
  let mut v60: u64; // q1 | stack - 0x1b8 | stack - 0x298
  let mut v61: *mut u64; // d0 | stack - 0x1b0 | stack - 0x290 | x0
  let mut v62: u64; // stack - 0x1a8
  let mut v63: u64; // stack - 0x1a0
  let mut v64: u64; // q1 | stack - 0x198 | stack - 0x278
  let mut v65: u64; // stack - 0x190
  let mut v66: u64; // q0 | stack - 0x188 | stack - 0x268
  let mut v67: u64; // stack - 0x180
  let mut v68: u64; // q1 | stack - 0x178 | stack - 0x258
  let mut v69: [u8; 16]; // q0 | stack - 0x170 | stack - 0x250
  let mut v70: u64; // d1 | stack - 0x160
  let mut v71: u64; // q1 | stack - 0x158
  let mut v72: u64; // q0 | stack - 0x140 | stack - 0x2e8
  let mut v73: u64; // d1 | stack - 0x138 | stack - 0x2e0 | x9
  let mut v74: u64; // q1 | stack - 0x130
  let mut v75: u64; // d0 | stack - 0x128
  let mut v76: u64; // q0 | stack - 0x120
  let mut v77: u64; // d1 | stack - 0x118
  let mut v78: u64; // q1 | stack - 0x110
  let mut v79: u64; // d0 | stack - 0x108
  let mut v80: u64; // q0 | stack - 0x100
  let mut v81: u64; // d1 | stack - 0xf8
  let mut v82: u64; // q1 | stack - 0xf0
  let mut v83: u64; // d0 | stack - 0xe8
  let mut v84: u64; // q0 | stack - 0xe0
  let mut v85: u64; // d1 | stack - 0xd8
  let mut v86: u64; // q1 | stack - 0xd0
  let mut v87: u64; // d0 | stack - 0xb8
  let mut v88: u64; // q0 | stack - 0xb0
  let mut v89: u64; // d0 | stack - 0xa8
  let mut v90: u64; // q0 | stack - 0xa0
  let mut v91: u64; // d1 | stack - 0x98
  let mut v92: u64; // q1 | stack - 0x90
  let mut v93: u64; // d0 | stack - 0x88
  let mut v94: u64; // q0 | stack - 0x80
  let mut v95: u64; // d1 | stack - 0x78
  let mut v96: u64; // q1 | stack - 0x70
  
  v8 = (**((a5 as i64 + 0x20) as *mut *mut *const ()))(a4);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v3,a1,a2);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
  v1 = v45;
  if v6 != core::ptr::null_mut__ { // branch-flip
    *v6 = 1;
    v6[1] = 1;
    v42 = 2;
    v15 = v3;
    v16 = v72;
    v17 = v73;
    v30 = v6;
    v31 = 0x10952eef8;
    v18 = 0xff;
    v22 = 0xff;
    v44 = 0;
    v2 = 2;
    v32 = 0;
    v34 = 0;
    v13 = 2;
    v26 = 0xff;
    v36 = 0;
    v45 &= 0xffffff00;
    v38._0_16_ = *a7;
    v39 = *(a7[1] as *mut u32);
    v41 = 0xffff;
    v40 = 0xffff;
    if a3 & 1 != 0 { // branch-flip
      v9 = __RNvMCshKE9c8cdGjb_11delta_iconsNtB2_13DeltaIconName4path(a3 >> 8);
      __RINvMs_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB5_16ContextMenuEntry16custom_icon_pathINtNtCshxvaOLs88l5_5alloc4sync3ArceEECs8hsSsqM5tuH_9delta_app(&mut v4,&mut v2,SUB168(v9,0),SUB168(v9,8));
    }
    else {
      v40 = (a3 >> 0x10) as u16;
      v65 = 0;
      v66 = v35;
      v67 = 0;
      v68 = v37;
      v58 = CONCAT71(v27,0xff);
      v57 = v25;
      v59 = v28;
      v60 = v29;
      v61 = v6;
      v62 = 0x10952eef8;
      v63 = 0;
      v64 = v33;
      v52 = CONCAT71(v19,0xff);
      v49 = v3;
      v50 = v72;
      v51 = v73;
      v55 = CONCAT71(v23,0xff);
      v53 = v20;
      v54 = v21;
      v56 = v24;
      v4 = CONCAT44(v10,2);
      v48 = CONCAT71(v14,2);
      v46 = v11;
      v47 = v12;
      v70 = CONCAT26(0xffff,CONCAT24(v40,v39));
      v71 = CONCAT44(v1,CONCAT11(v43,2) as u32) & 0xffffff00ffffffff;
      v69._0_16_ = v38._0_16_;
    }
    __RNvMs_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB4_16ContextMenuEntry6action(&mut v3,&mut v4,a4,a5);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
    if v6 != core::ptr::null_mut__ {
      *v6 = 1;
      v6[1] = 1;
      v6[2] = SUB168(v8,0);
      v6[3] = SUB168(v8,8);
      v8 = a6[1];
      *(&mut v6[4] as *mut [u8; 16]) = *a6;
      *(&mut v6[6] as *mut [u8; 16]) = v8;
      v7 = *v5[0];
      *v5[0] = v7 + -1;
      if v7 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(v5);
      }
      a0[0x14] = v89;
      a0[0x15] = v90;
      a0[0x16] = v91;
      a0[0x17] = v92;
      a0[0x18] = v93;
      a0[0x19] = v94;
      a0[0x1a] = v95;
      a0[0x1b] = v96;
      a0[0xc] = v83;
      a0[0xd] = v84;
      a0[0xe] = v85;
      a0[0xf] = v86;
      a0[4] = v75;
      a0[5] = v76;
      a0[6] = v77;
      a0[7] = v78;
      a0[8] = v79;
      a0[9] = v80;
      a0[10] = v81;
      a0[0xb] = v82;
      *a0 = v3;
      a0[1] = v72;
      a0[2] = v73;
      a0[3] = v74;
      a0[0x10] = v6 as u64;
      a0[0x11] = 0x10952f108;
      a0[0x12] = v87;
      a0[0x13] = v88;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
