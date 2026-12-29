// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::trim_unterminated_comment_reply_block
// Address: 0x1051fca28; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsd3o7nXBhynO_6thread37trim_unterminated_comment_reply_block(mut a0: u64, mut a1: u64) -> u64
{
  let mut v1: *mut i64; // x10
  let mut v2: u8; // w27
  let mut v3: [u8; 8]; // stack - 0x280 | w8
  let mut v4: u64; // d0 | stack - 0x138 | stack - 0x380
  let mut v5: [u8; 8]; // stack - 0x300
  let mut v6: i64; // stack - 0xa0 | x25 | x26
  let mut v7: [u8; 29]; // stack - 0x7d
  let mut v8: i64; // stack - 0xb8 | x8
  let mut v9: i64; // x8
  let mut v10: *mut i64; // x10 | x11
  let mut v11: i64; // stack - 0x388 | x0 | x11
  let mut v12: u64; // stack - 0x98 | x1 | x19 | x23
  let mut v13: *mut u64; // x20 | x22
  let mut v14: i64; // x1 | x24
  let mut v15: i64; // stack - 0xa0 | x26
  let mut v16: u64; // x28
  let mut v17: [u8; 16]; // x1:x0
  let mut v18: [u8; 16]; // x1:x0
  let mut v19: u64; // q0 | stack - 0x130 | stack - 0x378
  let mut v20: u64; // d1 | stack - 0x128 | stack - 0x370
  let mut v21: u64; // q1 | stack - 0x120 | stack - 0x368
  let mut v22: u64; // d0 | stack - 0x118 | stack - 0x360
  let mut v23: u64; // q0 | stack - 0x110 | stack - 0x358
  let mut v24: u64; // d1 | stack - 0x108 | stack - 0x350
  let mut v25: u64; // q1 | stack - 0x100 | stack - 0x348
  let mut v26: u64; // d0 | stack - 0x340 | stack - 0xf8
  let mut v27: u64; // q0 | stack - 0x338 | stack - 0xf0
  let mut v28: u64; // d1 | stack - 0x330 | stack - 0xe8
  let mut v29: u64; // q1 | stack - 0x328 | stack - 0xe0
  let mut v30: u64; // d0 | stack - 0x320 | stack - 0xd8
  let mut v31: u64; // q0 | stack - 0x318 | stack - 0xd0
  let mut v32: u64; // d1 | stack - 0x310 | stack - 0xc8
  let mut v33: u64; // q1 | stack - 0x308 | stack - 0xc0
  let mut v34: u64; // q0 | stack - 0x230 | stack - 0x2f8
  let mut v35: u64; // d1 | stack - 0x228 | stack - 0x2f0
  let mut v36: u64; // q1 | stack - 0x220 | stack - 0x2e8
  let mut v37: [u8; 16]; // q0 | stack - 0x218 | stack - 0x2e0
  let mut v38: [u8; 16]; // q1 | stack - 0x208 | stack - 0x2d0
  let mut v39: u64; // d0 | stack - 0x1f8 | stack - 0x2c0
  let mut v40: u64; // q0 | stack - 0x1f0 | stack - 0x2b8
  let mut v41: u64; // d1 | stack - 0x1e8 | stack - 0x2b0
  let mut v42: u64; // q1 | stack - 0x1e0 | stack - 0x2a8
  let mut v43: u64; // d0 | stack - 0x1d8 | stack - 0x2a0
  let mut v44: u64; // q0 | stack - 0x1d0 | stack - 0x298
  let mut v45: u64; // d1 | stack - 0x1c8 | stack - 0x290
  let mut v46: u64; // q1 | stack - 0x1c0 | stack - 0x288
  let mut v47: i64; // stack - 0x278 | x8
  let mut v48: u64; // stack - 0x270 | x1
  let mut v49: u64; // stack - 0x268 | x2
  let mut v50: u64; // stack - 0x260 | x0
  let mut v51: u8; // stack - 0x238 | w8
  let mut v52: u64; // q0 | stack - 0x230
  let mut v53: u64; // d1 | stack - 0x228
  let mut v54: u64; // q1 | stack - 0x220
  let mut v55: [u8; 16]; // q0 | stack - 0x218
  let mut v56: [u8; 16]; // q1 | stack - 0x208
  let mut v57: u64; // d0 | stack - 0x1f8
  let mut v58: u64; // q0 | stack - 0x1f0
  let mut v59: u64; // d1 | stack - 0x1e8
  let mut v60: u64; // q1 | stack - 0x1e0
  let mut v61: u64; // d0 | stack - 0x1d8
  let mut v62: u64; // q0 | stack - 0x1d0
  let mut v63: u64; // d1 | stack - 0x1c8
  let mut v64: u64; // q1 | stack - 0x1c0
  let mut v65: u64; // d0 | stack - 0x138
  let mut v66: u64; // q0 | stack - 0x130
  let mut v67: u64; // d1 | stack - 0x128
  let mut v68: u64; // q1 | stack - 0x120
  let mut v69: u64; // d0 | stack - 0x118
  let mut v70: u64; // q0 | stack - 0x110
  let mut v71: u64; // d1 | stack - 0x108
  let mut v72: u64; // q1 | stack - 0x100
  let mut v73: u64; // d0 | stack - 0xf8
  let mut v74: u64; // q0 | stack - 0xf0
  let mut v75: u64; // d1 | stack - 0xe8
  let mut v76: u64; // q1 | stack - 0xe0
  let mut v77: u64; // d0 | stack - 0xd8
  let mut v78: u64; // q0 | stack - 0xd0
  let mut v79: u64; // d1 | stack - 0xc8
  let mut v80: u64; // q1 | stack - 0xc0
  let mut v81: u64; // stack - 0xb0
  let mut v82: u64; // stack - 0x388 | stack - 0x98 | x0 | x1 | x11 | x21 | x23
  let mut v83: i64; // stack - 0x90 | x9
  let mut v84: u64; // stack - 0x88
  
  __RNvNtCsd3o7nXBhynO_6thread10generation24current_generation_state(v3);
  if v3[0] != 0x1 {
    if v3[0] == 0x7 {
      (**((v47 + 0x20) as *mut *mut *const ()))(v50,v48,v49);
      return 0;
    }
    return 0;
  }
  if v51 == 0xff {
    return 0;
  }
  v26 = v73;
  v27 = v74;
  v28 = v75;
  v29 = v76;
  v30 = v77;
  v31 = v78;
  v32 = v79;
  v33 = v80;
  v4 = v65;
  v19 = v66;
  v20 = v67;
  v21 = v68;
  v22 = v69;
  v23 = v70;
  v24 = v71;
  v25 = v72;
  v39 = v57;
  v40 = v58;
  v41 = v59;
  v42 = v60;
  v43 = v61;
  v44 = v62;
  v45 = v63;
  v46 = v64;
  v34 = v52;
  v35 = v53;
  v36 = v54;
  v37._0_16_ = v55._0_16_;
  v38._0_16_ = v56._0_16_;
  __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer11as_snapshot(v3,a0,a1);
  v17 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v3,&mut v4);
  if SUB168(v17,0) != 1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3); // return-dupe
    return 0;
  }
  v18 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v3,v5);
  v12 = SUB168(v18,8);
  if (SUB168(v18,0) != 1 || (v12 <= SUB168(v17,8))) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3);
    return 0;
  }
  __RNvNtCsd3o7nXBhynO_6thread13comment_reply25scan_comment_reply_blocks(&mut v6,v3,SUB168(v17,8),v12);
  v9 = v83 * 0x50;
  v1 = (v82 + v9) as *mut i64;
  v10 = v1; // branch-flip
  if v83 != 0 {
    v10 = (v82 + v9 + -0x50) as *mut i64;
    v14 = *v10;
    if v14 == -1 {
      /* kuna: unstructured goto to label_1051fcbb8 */ panic!("kuna: unstructured goto to label_1051fcbb8");
    }
    v11 = v1[-9];
    v15 = v1[-7];
    v2 = *(&mut v1[-1] as *mut u8);
    if v83 != 1 {
      v16 = (v9 - 0x50) as u64 / 0x50;
      v13 = (v82 + 8) as *mut u64;
      loop {
        if v13[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v13,v13[-1] * 0x18,8);
        }
        v13 = &mut v13[10];
        v16 -= 1;
        if !(v16 != 0) {
          break;
        }
      }
    }
    if v6 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v6 * 0x50,8);
    }
    if v2 & 1 == 0 {
      v83 = 1;
      v84 = 0;
      v6 = v15;
      v82 = v12;
      __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(v7,a1);
      __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorReATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB12_Ej1_ECsd3o7nXBhynO_6thread(&mut v8,a0,v7,&mut v6,a1);
      if v8 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v8 << 4,8);
      }
      if v14 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v14 * 0x18,8);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3);
      return 1;
    }
    if v14 == 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3);
      return 0;
    }
    v14 *= 0x18;
    v82 = v11;
  }
  else {
// label_1051fcbb8:
    if v10 as i64 - v82 != 0 {
      v12 = (v10 as i64 - v82) / 0x50;
      v13 = (v82 + 8) as *mut u64;
      loop {
        if v13[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v13,v13[-1] * 0x18,8);
        }
        v13 = &mut v13[10];
        v12 -= 1;
        if !(v12 != 0) {
          break;
        }
      }
    }
    if v6 == 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3);
      return 0;
    }
    v14 = v6 * 0x50;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v14,8);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3);
  return 0;
}
