// Generated rust pseudocode; not original source.
// Address: 0x105ea1778; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend35read_history_replication_pack_chunkB9_(mut a0: *mut u64, mut a1: [u8; 16], mut a2: u128, mut a3: [u8; 16], mut a4: u64, mut a5: *mut (), mut a6: *mut u64)
{
  let mut v1: u64; // stack - 0x1b8 | stack - 0x388 | x21 | x8
  let mut v2: u8; // stack - 0x38c | w8
  let mut v3: *mut [u8; 16]; // stack - 0x268 | stack - 0x3f0 | stack - 0x410 | stack - 0x428 | x1 | x24 | x8
  let mut v4: [u8; 16]; // q0 | stack - 0x244 | stack - 0x248 | stack - 0x250 | stack - 0x2b8 | stack - 0x360 | x1:x0
  let mut v5: [u8; 16]; // q0 | stack - 0x238 | stack - 0x23c | stack - 0x244 | stack - 0x300
  let mut v6: [u8; 16]; // q1 | stack - 0x234 | stack - 0x238 | stack - 0x240 | stack - 0x350
  let mut v7: [u8; 8]; // d0 | q0 | stack - 0x1c0 | stack - 0x23c | stack - 0x240 | stack - 0x244 | stack - 0x248 | stack - 0x250 | stack - 0x3b8 | stack - 0xe0 | w24 | w8 | x26 | x8 | x9
  let mut v8: [u8; 8]; // q0 | q1 | stack - 0x120 | stack - 0x1b0 | stack - 0x234 | stack - 0x238 | x8
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x198 | stack - 0x230 | stack - 0x234 | stack - 0x238 | stack - 0x380 | stack - 0xc0
  let mut v10: [u8; 16]; // q0 | q1 | stack - 0x234 | stack - 0x238 | stack - 0x260 | x2
  let mut v11: [u8; 16]; // d1 | q0 | q1 | ram 0x10993c148 | stack - 0x150 | stack - 0x234 | stack - 0x238 | stack - 0x348
  let mut v12: [u8; 16]; // q0 | stack - 0x230 | stack - 0x234 | stack - 0x238 | stack - 0x380 | stack - 0xc0
  let mut v13: [u8; 16]; // q1 | q3 | stack - 0x220 | stack - 0x330
  let mut v14: [u8; 16]; // q0 | stack - 0xf8
  let mut v15: [u8; 16]; // stack - 0x288
  let mut v16: *mut u8; // stack - 0x228 | stack - 0x420 | x11 | x8
  let mut v17: u32; // stack - 0x250 | stack - 0x3b8 | stack - 0x420 | w14 | w19 | w24 | w8 | w9
  let mut v18: u64; // d0 | stack - 0x250 | stack - 0x360 | x19 | x8
  let mut v19: *mut i64; // stack - 0x298 | x8
  let mut v20: i64; // stack - 0x2c0 | x24 | x8
  let mut v21: [u8; 8]; // d0 | q0 | stack - 0x1c0 | x26 | x8
  let mut v22: u32; // stack - 0x248
  let mut v23: [u8; 16]; // q1 | stack - 0x260 | stack - 0x2a8 | x8
  let mut v24: *mut i64; // stack - 0x2c8 | x24 | x8 | x9
  let mut v25: *mut i64; // q0 | stack - 0x248 | stack - 0x358 | x8
  let mut v26: u32; // stack - 0x240
  let mut v27: *mut i64; // d1 | d2 | q1 | stack - 0x220 | stack - 0x368 | stack - 0xb0 | x8
  let mut v28: [u8; 16]; // q1 | stack - 0x1b0 | stack - 0x200 | x8
  let mut v29: *mut i64; // stack - 0x1e0 | x8
  let mut v30: *mut u8; // stack - 0x130 | x8
  let mut v31: *mut *mut u8; // stack - 0x108 | stack - 0x3e8 | x22 | x8 | x9
  let mut v32: *mut u8; // stack - 0x90
  let mut v33: *mut *mut u8; // stack - 0x80 | x8
  let mut v34: [u8; 16]; // q0 | ram 0x10993c138 | stack - 0x158 | stack - 0x160 | stack - 0x228 | stack - 0x23c | stack - 0x240 | stack - 0x244 | stack - 0x248 | stack - 0x358 | stack - 0x398 | x27 | x8 | x9
  let mut v35: i64; // d0 | stack - 0x270 | stack - 0x418 | x8
  let mut v36: i64; // stack - 0x178
  let mut v37: u64; // q0 | stack - 0x1b8 | stack - 0x3b8 | stack - 0xd0 | x20 | x24 | x25 | x8
  let mut v38: u64; // d0 | stack - 0x24c | stack - 0x308
  let mut v39: u64; // stack - 0x1a8 | x8
  let mut v40: *mut i64; // q1 | stack - 0x238 | stack - 0x348 | x8
  let mut v41: *mut [u8; 16]; // d1 | stack - 0x1a0 | stack - 0x240 | stack - 0x268 | stack - 0x288 | stack - 0x3b8 | stack - 0x3d8 | stack - 0x400 | stack - 0x428 | stack - 0xd0 | stack - 0xd8 | x0 | x1 | x10 | x11 | x24 | x25 | x26 | x28 | x8 | x9
  let mut v42: *mut i64; // q1 | stack - 0x220 | stack - 0x368 | stack - 0xb0 | x8
  let mut v43: u64; // stack - 0x234 | stack - 0x238 | stack - 0x23c | stack - 0x240 | stack - 0xd8 | x1 | x10 | x28 | x8 | x9
  let mut v44: *mut [u8; 16]; // q2 | stack - 0x208 | stack - 0x3d8 | stack - 0xd0 | stack - 0xd8 | x0 | x1 | x25 | x28
  let mut v45: *mut u64; // x0
  let mut v46: *mut u8; // stack - 0x1e8 | stack - 0x3b0 | stack - 0xb8 | x10 | x8 | x9
  let mut v47: *mut [u8; 16]; // stack - 0x1b8 | stack - 0x3a0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | x0 | x20 | x8 | x9
  let mut v48: i64; // d0 | q0 | stack - 0x1b0 | stack - 0x248 | stack - 0x2b8 | stack - 0x410 | tmp_ldxn | x8 | x9
  let mut v49: *mut u8; // stack - 0x288 | x8
  let mut v50: *mut i64; // x28 | x8
  let mut v51: u64; // stack - 0x360 | stack - 0x398 | x0 | x19 | x27 | x8 | x9
  let mut v52: *mut [u8; 16]; // stack - 0x1b8 | stack - 0x3a0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | stack - 0x3d8 | stack - 0x400 | stack - 0x420 | x1 | x14 | x24 | x26 | x8 | x9
  let mut v53: u32; // stack - 0x24c | stack - 0x250 | w13 | w19
  let mut v54: u64; // x21
  let mut v55: *mut u64; // stack - 0x240 | x22
  let mut v56: u32; // stack - 0x24c | w23
  let mut v57: *mut [u8; 16]; // stack - 0x1b8 | stack - 0xd0 | x24 | x25
  let mut v58: i64; // stack - 0x270 | stack - 0x2c0 | stack - 0x418 | x24 | x8
  let mut v59: u64; // d2 | stack - 0x1a8 | stack - 0x228 | stack - 0x3d8 | x24 | x26 | x8
  let mut v60: *mut [u8; 16]; // stack - 0x1b8 | stack - 0xd0 | x24 | x25
  let mut v61: [u8; 8]; // d0 | stack - 0x1c0 | stack - 0x250 | stack - 0xe0 | x26
  let mut v62: *mut i64; // stack - 0x2c8 | x24 | x26 | x28
  let mut v63: u64; // q0 | stack - 0x158 | stack - 0x228 | stack - 0x398 | x27 | x8 | x9
  let mut v64: u64; // x24 | x27
  let mut v65: *mut u64; // stack - 0x250 | x28
  let mut v66: *mut i64; // x28
  let mut v67: u64; // d1
  let mut v68: u64; // q1
  let mut v69: [u8; 16]; // d2 | q1 | q2 | stack - 0x1a8 | stack - 0x220 | stack - 0x228 | stack - 0x370 | stack - 0x3d8 | stack - 0xb0 | x26
  let mut v70: *mut [u8; 16]; // stack - 0x3b8 | stack - 0x420 | x24 | x8
  let mut v71: *mut [u8; 16]; // stack - 0x1b0 | stack - 0x408 | stack - 0xc8 | x8
  let mut v72: *mut [u8; 16]; // stack - 0x218 | stack - 0x3d8 | stack - 0x400 | stack - 0xa8 | x1 | x11 | x12 | x24 | x26 | x8 | x9
  let mut v73: *mut [u8; 16]; // q1 | stack - 0x1a8 | stack - 0x238 | stack - 0x3f8 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x11 | x12 | x25 | x9
  let mut v74: *mut [u8; 16]; // stack - 0x1c0 | stack - 0x3f0 | stack - 0x410 | stack - 0xa0 | stack - 0xd8 | x1 | x11 | x8 | x9
  let mut v75: *mut [u8; 16]; // d1 | stack - 0x1a0 | stack - 0x240 | stack - 0x268 | stack - 0x3b8 | stack - 0x3d8 | stack - 0x400 | stack - 0x428 | stack - 0xd0 | stack - 0xd8 | x0 | x1 | x10 | x11 | x24 | x26 | x28 | x8 | x9
  let mut v76: *mut [u8; 16]; // stack - 0x3a0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | x10 | x8 | x9
  let mut v77: *mut [u8; 16]; // stack - 0x3a0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | x10 | x13 | x8 | x9
  let mut v78: *mut [u8; 16]; // stack - 0x1b8 | stack - 0x3a0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | stack - 0x420 | x1 | x14 | x24 | x26 | x8 | x9
  let mut v79: [u8; 16]; // d1 | q1 | q2 | stack - 0x188 | stack - 0x190 | stack - 0x220 | stack - 0x368 | stack - 0x370 | stack - 0xb0
  let mut v80: u64; // d1 | stack - 0x240 | stack - 0x350
  let mut v81: u64; // stack - 0x340
  let mut v82: *mut u8; // stack - 0x228 | stack - 0x338 | stack - 0xb8
  let mut v83: u64; // d0 | stack - 0x320 | stack - 0xe0
  let mut v84: u64; // q0 | stack - 0x318 | stack - 0xd8
  let mut v85: u64; // q0 | stack - 0x244 | stack - 0x300
  let mut v86: u64; // stack - 0x23c | stack - 0x2f8 | x8
  let mut v87: [u8; 16]; // d0 | q0 | stack - 0x2f0
  let mut v88: *mut i64; // d1 | stack - 0x220 | stack - 0x2e0
  let mut v89: *mut [u8; 16]; // q1 | stack - 0x218 | stack - 0x2d8
  let mut v90: u64; // stack - 0x210 | stack - 0x2d0 | x8
  let mut v91: [u8; 16]; // d1 | q0 | stack - 0x240 | stack - 0x248 | stack - 0x270 | stack - 0x2b0 | stack - 0x2b8 | x8
  let mut v92: *mut [u8; 16]; // stack - 0x290 | stack - 0xd8 | x28
  let mut v93: u64; // stack - 0x278 | stack - 0xc0 | x9
  let mut v94: *mut [u8; 16]; // q0 | stack - 0x268 | stack - 0x428 | x1 | x24 | x9
  let mut v95: u32; // stack - 0x24c | stack - 0x3c8 | stack - 0x3d0 | w13 | w23 | w8 | w9
  let mut v96: u32; // stack - 0x244
  let mut v97: u32; // stack - 0x23c
  let mut v98: u32; // stack - 0x238
  let mut v99: u32; // stack - 0x234
  let mut v100: *mut [u8; 16]; // d0 | d1 | stack - 0x230 | stack - 0x2f0 | x8 | x9
  let mut v101: *mut u8; // d1 | q0 | q1 | stack - 0x228 | stack - 0x2e8 | stack - 0x338 | stack - 0x370 | stack - 0x420 | stack - 0xb8 | x1 | x11 | x8
  let mut v102: *mut [u8; 16]; // q1 | q2 | stack - 0x218 | stack - 0xa8 | x12 | x8
  let mut v103: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x208 | stack - 0x210 | x1 | x11 | x8
  let mut v104: u64; // stack - 0x1f0 | x8
  let mut v105: *mut u8; // stack - 0x1e8 | stack - 0x3b0 | stack - 0xb8 | x1 | x10 | x8 | x9
  let mut v106: u64; // stack - 0x1d8
  let mut v107: u64; // stack - 0x1c8
  let mut v108: *mut [u8; 16]; // stack - 0x110 | stack - 0x1a0 | stack - 0x230 | stack - 0x3b8 | stack - 0x3d8 | x1 | x8 | x9
  let mut v109: u64; // stack - 0x198
  let mut v110: u64; // d1 | stack - 0x190 | stack - 0x370 | x8
  let mut v111: u64; // q1 | stack - 0x188 | stack - 0x368
  let mut v112: *mut [u8; 16]; // stack - 0x170 | stack - 0xd8 | x8
  let mut v113: *mut [u8; 16]; // stack - 0x168 | stack - 0xd0 | x10
  let mut v114: u64; // stack - 0x140 | x0
  let mut v115: u64; // stack - 0x138 | x1
  let mut v116: u64; // stack - 0x128
  let mut v117: [u8; 16]; // q1 | stack - 0x120
  let mut v118: *mut [u8; 16]; // stack - 0x110 | x8
  let mut v119: *mut [u8; 16]; // stack - 0x100
  let mut v120: u64; // stack - 0xc0 | stack - 0xe8 | x10
  let mut v121: *mut [u8; 16]; // q1 | stack - 0x1a8 | stack - 0x230 | stack - 0x238 | stack - 0x280 | stack - 0x3f8 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x11 | x12 | x25 | x8 | x9
  let mut v122: u64; // stack - 0x230 | stack - 0xc0 | x10 | x8 | x9
  let mut v123: *mut u8; // d1 | stack - 0x1e8 | stack - 0x228 | stack - 0x370 | stack - 0x3b0 | stack - 0xb8 | x1 | x10 | x8 | x9
  let mut v124: *mut [u8; 16]; // stack - 0x218 | stack - 0xa8 | x11 | x8
  let mut v125: *mut [u8; 16]; // stack - 0xa0 | x8
  let mut v126: u64; // stack - 0x88
  let mut v127: *mut *const (); // stack - 0x78
  
  v46 = *((a5 as i64 + 0x18) as *mut *mut u8);
  v2 = *((a5 as i64 + 0x50) as *mut u8);
  v51 = *((a5 as i64 + 0x40) as *mut u64);
  v1 = *((a5 as i64 + 0x48) as *mut u64);
  v55 = (a5 as i64 + 0x28) as *mut u64;
  v47 = *v55 as *mut [u8; 16];
  v54 = 0x18;
  v76 = v47;
  v77 = v47;
  v78 = v47;
  loop {
    v59 = *a6;
    v64 = a6[1];
    *a6 = 5;
    v48 = v59 - 2;
    if v59 <= 1 {
      v48 = 1;
    }
    if v48 != 1 {
      if v48 != 2 {
        if v48 != 3 {
          *a6 = 0;
          a6[2] = 0xffffffffffffffff;
          __RNvNtCs3D23YHuNlAj_7deltadb19history_replication38encode_history_replication_pack_prefix(&mut v17,a5);
          if CONCAT44(v95,v17) == 0xffffffffffffffff {
            *(a0 as *mut u32) = 10;
            a0[1] = CONCAT44(v96,v22);
            return;
          }
          a0[1] = CONCAT44(v95,v17);
          a0[2] = CONCAT44(v96,v22);
          a0[3] = CONCAT44(v97,v26);
          *(a0 as *mut u32) = 0xffffffff;
          return;
        }
        a0[1] = 0xfffffffffffffffe;
        /* kuna: unstructured goto to label_105ea2d68 */ panic!("kuna: unstructured goto to label_105ea2d68");
      }
      a6[0x11] = *((a5 as i64 + 0x30) as *mut u64);
      __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&mut v17,a4,a5);
      if v17 != 0xffffffff {
        v47 = CONCAT44(v96,v22) as *mut [u8; 16];
        v55 = CONCAT44(v97,v26) as *mut u64;
        v54 = CONCAT44(v99,v98);
        v87._8_8_ = v101 as u64;
        v87._0_8_ = v100 as u64;
        v88 = v27;
        v89 = v102;
        v90 = v103._0_8_;
        v53 = v17;
        v56 = v95;
        /* kuna: unstructured goto to label_105ea2b04 */ panic!("kuna: unstructured goto to label_105ea2b04");
      }
      v19 = CONCAT44(v96,v22) as *mut i64;
      v30 = 0x1091eb7b4 as *mut u8;
      v116 = 0x21;
      if 0 <= (v46 as i64) { // branch-flip
        v43 = v19[0xe] as *mut [u8; 16];
        v7._0_8_ = 1;
        v122 = 1;
        v123 = v46;
        __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&mut v17,a4 + 0x88,0x1091ed79e as *mut u8,0x8e,v7,2,1);
        v47 = CONCAT44(v96,v22) as *mut [u8; 16];
        if CONCAT44(v95,v17) != -1 { // branch-flip
          v48 = CONCAT44(v97,v26);
          v8._8_4_ = v98;
          v8._0_8_ = v48 as [u8; 8];
          v8._12_4_ = v99;
          v108 = v100;
          v37 = v47;
          v21._0_8_ = CONCAT44(v95,v17) as [u8; 8];
          if v48 != 0 { // branch-flip
            v51 = *(*v47 as *mut u64);
            v34._0_16_ = *(&mut (*v47)[8] as *mut [u8; 16]);
            v11._0_16_ = *(&mut v47[1][8] as *mut [u8; 16]);
            v52 = (v47 as i64 + (v48 + -1) * 0x28) as *mut [u8; 16];
            v4._0_16_ = *v52;
            v67 = *(v52[1] as *mut u64);
            v68 = *(&mut v52[1][8] as *mut u64);
            *(v47[2] as *mut u64) = *(v52[2] as *mut u64);
            *v47 = v4._0_16_;
            *(v47[1] as *mut u64) = v67;
            *(&mut v47[1][8] as *mut u64) = v68;
            v8._0_8_ = (v48 + -1) as [u8; 8];
            v48 = *(*v39 as *mut i64) + -1;
            *(*v39 as *mut i64) = v48;
          }
          else {
            v51 = 0xffffffffffffffff;
            v48 = *(*v39 as *mut i64) + -1;
            *(*v39 as *mut i64) = v48;
          }
          if v48 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v39);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(v21);
          if v21._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v21._0_8_ as i64 * 0x28,8);
          }
          if v51 != 0xffffffffffffffff {
            v80 = SUB168(v34._0_16_,8);
            v25 = SUB168(v34._0_16_,0);
            v81 = SUB168(v11._0_16_,8);
            v40 = SUB168(v11._0_16_,0);
            v18 = v51;
            if 3 <= (v7._0_8_ as u64) {
              if (v7._0_8_ != 3 && (v43 == 0xffffffffffffffff as *mut [u8; 16])) {
                v48 = *(*v41 as *mut i64) + -1;
                *(*v41 as *mut i64) = v48;
                if v48 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v41);
                }
              }
              else if v43 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v43,1);
              }
            }
            if 3 <= v122 {
              if (v122 != 3 && (v123 == 0xffffffffffffffff as *mut u8)) {
                v48 = *v42;
                *v42 = v48 + -1;
                if v48 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v42);
                }
              }
              else if v123 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v123,1);
              }
            }
            v55 = &mut v18;
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getNtB6_7SqlBlobEBa_(&mut v17,&mut v18,0x1091ed82c as *mut u8,0x18);
            v51 = CONCAT44(v95,v17);
            v47 = CONCAT44(v96,v22) as *mut [u8; 16];
            if v51 != 0xfffffffffffffffe {
              v1 = CONCAT44(v97,v26);
              v48 = *v40;
              *v40 = v48 + -1;
              if v48 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v40);
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v18);
              if v18 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v18 << 5,8);
              }
              v48 = *v19;
              *v19 = v48 + -1;
              LORelease();
              if v48 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&mut v19);
              }
              a0[1] = v51;
              a0[2] = v47 as u64;
              a0[3] = v1;
              /* kuna: unstructured goto to label_105ea2d68 */ panic!("kuna: unstructured goto to label_105ea2d68");
            }
            v48 = *v40;
            *v40 = v48 + -1;
            if v48 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v40);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v18);
            if v18 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v18 << 5,8);
            }
            /* kuna: unstructured goto to label_105ea315c */ panic!("kuna: unstructured goto to label_105ea315c");
          }
          v119 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v31 = (a5 as i64 + 0x18) as *mut *mut u8;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v22,0x109358f7c,&mut v31);
          a4 = v95 as u64;
          v47 = CONCAT44(v96,v22) as *mut [u8; 16];
          v55 = CONCAT44(v97,v26) as *mut u64;
          v54 = CONCAT44(v99,v98);
          v87._8_8_ = v101 as u64;
          v87._0_8_ = v100 as u64;
          v88 = v27;
          v89 = v102;
          v90 = v103._0_8_;
          v53 = 8;
        }
        else {
          v53 = 10;
        }
        if 3 <= (v7._0_8_ as u64) {
          if (v7._0_8_ != 3 && (v43 == 0xffffffffffffffff as *mut [u8; 16])) {
            v48 = *(*v41 as *mut i64) + -1;
            *(*v41 as *mut i64) = v48;
            if v48 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v41);
            }
          }
          else if v43 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v43,1);
          }
        }
        if 3 <= v122 {
          if (v122 != 3 && (v123 == 0xffffffffffffffff as *mut u8)) {
            v48 = *v42;
            *v42 = v48 + -1;
            if v48 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v42);
            }
          }
          else if v123 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v123,1);
          }
        }
      }
      else {
        v31 = &mut v30;
        v119 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        v47 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&mut v31) as *mut [u8; 16];
// label_105ea315c:
        v53 = 10;
      }
      v56 = a4 as u32;
      v48 = *v19;
      *v19 = v48 + -1;
      LORelease();
      if v48 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&mut v19);
      }
// label_105ea2b04:
      *(a0 as *mut u32) = v53;
      *((a0 as i64 + 4) as *mut u32) = v56;
      a0[1] = v47 as u64;
      a0[2] = v55 as u64;
      a0[3] = v54;
      a0[4] = v87._0_8_;
      a0[5] = v87._8_8_;
      a0[6] = v88 as u64;
      a0[7] = v89 as u64;
      a0[8] = v90;
      return;
    }
    v18 = a6[2];
    v25 = a6[3] as *mut i64;
    v80 = a6[4];
    v40 = a6[5] as *mut i64;
    v13._0_16_ = *(&mut a6[8] as *mut [u8; 16]);
    v82 = SUB168(*(&mut a6[6] as *mut [u8; 16]),8);
    v81 = SUB168(*(&mut a6[6] as *mut [u8; 16]),0);
    if v18 != 0xffffffffffffffff {
      __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunkB9_(&mut v17,a4,a5,&mut v18,&mut a6[10]);
      if v17 != 0xffffffff {
        v7._4_4_ = v97;
        v7._0_4_ = v26;
        v43._0_4_ = v98;
        v43._4_4_ = v99;
        a0[4] = v100 as u64;
        a0[5] = v101 as u64;
        a0[6] = v27 as u64;
        a0[7] = v102 as u64;
        a0[8] = v103._0_8_;
        *(&mut a0[2] as *mut [u8; 16]) = v7._0_16_;
        *(a0 as *mut u32) = v17;
        *((a0 as i64 + 4) as *mut u32) = v95;
        a0[1] = CONCAT44(v96,v22);
        /* kuna: unstructured goto to label_105ea3364 */ panic!("kuna: unstructured goto to label_105ea3364");
      }
      v63 = CONCAT44(v96,v22);
      v83 = CONCAT44(v97,v26);
      v84 = CONCAT44(v99,v98);
      v43 = v84 as *mut [u8; 16];
      v7._0_8_ = v83 as [u8; 8];
      if v63 != 0xfffffffffffffffe {
        v95 = (v18 >> 0x20) as u32;
        v17 = v18 as u32;
        v96 = ((v25 as u64) >> 0x20) as u32;
        v22 = SUB84(v25,0);
        v97 = (v80 >> 0x20) as u32;
        v26 = v80 as u32;
        v99 = ((v40 as u64) >> 0x20) as u32;
        v98 = SUB84(v40,0);
        v101 = v82;
        v100 = v81 as *mut [u8; 16];
        v102 = SUB168(v13._0_16_,8);
        v27 = SUB168(v13._0_16_,0);
        if ((*a6 <= 1 && (a6[2] != 0xffffffffffffffff)) && (a6[2] == 2)) {
          v48 = *(a6[3] as *mut i64);
          *(a6[3] as *mut i64) = v48 + -1;
          LORelease();
          if v48 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut a6[3]);
          }
        }
        *a6 = v59;
        a6[1] = v64;
        a6[2] = CONCAT44(v95,v17);
        a6[3] = CONCAT44(v96,v22);
        a6[4] = CONCAT44(v97,v26);
        a6[5] = CONCAT44(v99,v98);
        a6[6] = v100 as u64;
        a6[7] = v101 as u64;
        a6[8] = v27 as u64;
        a6[9] = v102 as u64;
        a0[1] = v63;
        a0[2] = v83;
        a0[3] = v84;
        /* kuna: unstructured goto to label_105ea2d68 */ panic!("kuna: unstructured goto to label_105ea2d68");
      }
    }
    if v2 != 0x2 {
      v43 = 0x2a as *mut [u8; 16];
      v7._0_8_ = 0x1091f1ed2;
      if 0 <= (v51 as i64) { // branch-flip
        v43 = 0x29 as *mut [u8; 16];
        v7._0_8_ = 0x1091f1efc;
        if (v1 as i64) < 0 {
          /* kuna: unstructured goto to label_105ea3208 */ panic!("kuna: unstructured goto to label_105ea3208");
        }
        v63 = v51;
        if v59 == 1 {
          v43 = 0x26 as *mut [u8; 16];
          v7._0_8_ = 0x1091e2bc7;
          if (v64 as i64) < 0 {
            /* kuna: unstructured goto to label_105ea3208 */ panic!("kuna: unstructured goto to label_105ea3208");
          }
          v63 = v64 + 1;
          if !SCARRY8(v64,1) {
            /* kuna: unstructured goto to label_105ea18e4 */ panic!("kuna: unstructured goto to label_105ea18e4");
          }
          v75 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091deed7,0x31) as *mut [u8; 16];
          /* kuna: unstructured goto to label_105ea322c */ panic!("kuna: unstructured goto to label_105ea322c");
        }
// label_105ea18e4:
        if v1 < v63 {
          v61 = 0xffffffffffffffff;
          /* kuna: unstructured goto to label_105ea18f8 */ panic!("kuna: unstructured goto to label_105ea18f8");
        }
        __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&mut v17,a4,a5);
        v4._0_16_ = v91._0_16_;
        v52 = (v17 as u64) as *mut [u8; 16];
        if v17 != 0xffffffff { // branch-flip
          v75 = CONCAT44(v96,v22) as *mut [u8; 16];
          v73 = CONCAT44(v97,v26) as *mut [u8; 16];
          v12._4_4_ = v99;
          v12._0_4_ = v98;
          v12._8_8_ = v100 as u64;
          v69._8_8_ = v27 as u64;
          v69._0_8_ = v101 as u64;
          v76 = ((v95 >> 8) as u64) as *mut [u8; 16];
          v74 = v103._0_8_ as *mut [u8; 16];
          v72 = v102;
          v53 = v95;
        }
        else {
          v24 = CONCAT44(v96,v22) as *mut i64;
          v48 = v24[0xe];
          v20 = 1;
          v91._0_8_ = v48;
          v34._8_8_ = v63;
          v34._0_8_ = 1;
          v37 = v1 as *mut [u8; 16];
          v21._0_8_ = 1;
          v32 = 0x1091eb7b4 as *mut u8;
          v126 = 0x21;
          if 0 <= (v46 as i64) {
            v95 = 0;
            v17 = 1;
            v96 = ((v48 as u64) >> 0x20) as u32;
            v22 = v48 as u32;
            v97 = SUB164(v4._0_16_,0xc);
            v26 = SUB164(v4._0_16_,8);
            v99 = SUB164(v23._0_16_,4);
            v98 = SUB164(v23._0_16_,0);
            v100 = 0x1 as *mut [u8; 16];
            v27 = v11._0_8_ as *mut i64;
            v102 = v11._8_8_ as *mut [u8; 16];
            v103._0_16_ = v21._0_16_;
            v28._0_16_ = v8._0_16_;
            v104 = 1;
            v101 = v63 as *mut u8;
            v105 = v46;
            __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(v7,a4 + 0x88,0x1091eb7d5 as *mut u8,299,&mut v17,4,1);
            v44 = v43;
            if v7._0_8_ == 0xffffffffffffffff {
              if 3 <= CONCAT44(v95,v17) {
                if (CONCAT44(v95,v17) != 3 && (CONCAT44(v96,v22) == -1)) {
                  v48 = *(CONCAT44(v97,v26) as *mut i64) + -1;
                  *(CONCAT44(v97,v26) as *mut i64) = v48;
                  if v48 == 0 {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v26);
                  }
                }
                else if CONCAT44(v96,v22) != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v97,v26),CONCAT44(v96,v22),1);
                }
              }
              if (0x3 as *mut [u8; 16]) <= v100 {
                if (v100 != 0x3 as *mut [u8; 16] && (v101 == 0xffffffffffffffff as *mut u8)) {
                  v48 = *v27;
                  *v27 = v48 + -1;
                  if v48 + -1 == 0 {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v27);
                  }
                }
                else if v101 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v101,1);
                }
              }
              if 3 <= (v103._0_8_ as u64) {
                if (v103._0_8_ != 3 && (v103._8_8_ == -1)) {
                  v48 = *(v28._0_8_ as *mut i64);
                  *(v28._0_8_ as *mut i64) = v48 + -1;
                  if v48 + -1 == 0 {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v28);
                  }
                }
                else if v103._8_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28._0_8_,v103._8_8_,1);
                }
              }
              if 3 <= v104 {
                if (v104 != 3 && (v105 == 0xffffffffffffffff as *mut u8)) {
                  v48 = *v29;
                  *v29 = v48 + -1;
                  if v48 + -1 == 0 {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v29);
                  }
                }
                else if v105 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v105,1);
                }
              }
              /* kuna: unstructured goto to label_105ea1f3c */ panic!("kuna: unstructured goto to label_105ea1f3c");
            }
            v93 = v122;
            v19 = v7._0_8_ as *mut i64;
            v92 = v43;
            if v41 != core::ptr::null_mut__ { // branch-flip
              v58 = *(*v43 as *mut i64);
              v35 = *(&mut (*v43)[8] as *mut i64);
              v94 = *(v43[1] as *mut *mut [u8; 16]);
              v10._0_16_ = *(&mut v43[1][8] as *mut [u8; 16]);
              v49 = &mut v41[-1][0xf];
              v52 = (v43 as i64 + v49 as i64 * 0x28) as *mut [u8; 16];
              v4._0_16_ = *v52;
              v67 = *(v52[1] as *mut u64);
              v68 = *(&mut v52[1][8] as *mut u64);
              *(v43[2] as *mut u64) = *(v52[2] as *mut u64);
              *v43 = v4._0_16_;
              *(v43[1] as *mut u64) = v67;
              *(&mut v43[1][8] as *mut u64) = v68;
              v48 = *(*v121 as *mut i64) + -1;
              *(*v121 as *mut i64) = v48;
            }
            else {
              v58 = -1;
              v48 = *(*v121 as *mut i64) + -1;
              *(*v121 as *mut i64) = v48;
              v49 = core::ptr::null_mut__;
            }
            v15._8_8_ = v121 as u64;
            v15._0_8_ = v49 as u64;
            if v48 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v15[8]);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v19);
            if v19 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v19 as i64 * 0x28,8);
            }
            if v58 == -1 {
              if 3 <= CONCAT44(v95,v17) {
                if (CONCAT44(v95,v17) != 3 && (CONCAT44(v96,v22) == -1)) {
                  v48 = *(CONCAT44(v97,v26) as *mut i64) + -1;
                  *(CONCAT44(v97,v26) as *mut i64) = v48;
                  if v48 == 0 {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v26);
                  }
                }
                else if CONCAT44(v96,v22) != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v97,v26),CONCAT44(v96,v22),1);
                }
              }
              if (0x3 as *mut [u8; 16]) <= v100 {
                if (v100 != 0x3 as *mut [u8; 16] && (v101 == 0xffffffffffffffff as *mut u8)) {
                  v48 = *v27;
                  *v27 = v48 + -1;
                  if v48 + -1 == 0 {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v27);
                  }
                }
                else if v101 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v101,1);
                }
              }
              if 3 <= (v103._0_8_ as u64) {
                if (v103._0_8_ != 3 && (v103._8_8_ == -1)) {
                  v48 = *(v28._0_8_ as *mut i64);
                  *(v28._0_8_ as *mut i64) = v48 + -1;
                  if v48 + -1 == 0 {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v28);
                  }
                }
                else if v103._8_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28._0_8_,v103._8_8_,1);
                }
              }
              if 3 <= v104 {
                if (v104 != 3 && (v105 == 0xffffffffffffffff as *mut u8)) {
                  v48 = *v29;
                  *v29 = v48 + -1;
                  if v48 + -1 == 0 {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v29);
                  }
                }
                else if v105 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v105,1);
                }
              }
              v61 = 0xffffffffffffffff;
              v48 = *v24;
              *v24 = v48 + -1;
              LORelease();
              v52 = v78;
              /* kuna: unstructured goto to label_105ea20f4 */ panic!("kuna: unstructured goto to label_105ea20f4");
            }
            v91._8_8_ = v94 as u64;
            v91._0_8_ = v35;
            v23._0_16_ = v10._0_16_;
            v20 = v58;
            if 3 <= CONCAT44(v95,v17) {
              if (CONCAT44(v95,v17) != 3 && (CONCAT44(v96,v22) == -1)) {
                v48 = *(CONCAT44(v97,v26) as *mut i64) + -1;
                *(CONCAT44(v97,v26) as *mut i64) = v48;
                if v48 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v26);
                }
              }
              else if CONCAT44(v96,v22) != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v97,v26),CONCAT44(v96,v22),1);
              }
            }
            if (0x3 as *mut [u8; 16]) <= v100 {
              if (v100 != 0x3 as *mut [u8; 16] && (v101 == 0xffffffffffffffff as *mut u8)) {
                v48 = *v27;
                *v27 = v48 + -1;
                if v48 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v27);
                }
              }
              else if v101 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v101,1);
              }
            }
            if 3 <= (v103._0_8_ as u64) {
              if (v103._0_8_ != 3 && (v103._8_8_ == -1)) {
                v48 = *(v28._0_8_ as *mut i64);
                *(v28._0_8_ as *mut i64) = v48 + -1;
                if v48 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v28);
                }
              }
              else if v103._8_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28._0_8_,v103._8_8_,1);
              }
            }
            if 3 <= v104 {
              if (v104 != 3 && (v105 == 0xffffffffffffffff as *mut u8)) {
                v48 = *v29;
                *v29 = v48 + -1;
                if v48 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v29);
                }
              }
              else if v105 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v105,1);
              }
            }
            v4._0_16_ = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&mut v20,0x1091eb900 as *mut u8,0xb);
            v52 = SUB168(v4._0_16_,8);
            v9._0_16_ = v12._0_16_;
            v79._0_16_ = v69._0_16_;
            if SUB168(v4._0_16_,0) & 1 != 0 {
              v75 = v52;
// label_105ea1c14:
              v70 = 0xa as *mut [u8; 16];
// label_105ea1c84:
              v61 = 0xfffffffffffffffe;
              v78 = v70;
// label_105ea1c88:
              v48 = *(v23._0_8_ as *mut i64);
              *(v23._0_8_ as *mut i64) = v48 + -1;
              if v48 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v23);
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v20);
              if v20 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91._0_8_,v20 << 5,8);
              }
              v48 = *v24;
              *v24 = v48 + -1;
              LORelease();
              v12._0_16_ = v9._0_16_;
              v69._0_16_ = v79._0_16_;
              v52 = v78;
              /* kuna: unstructured goto to label_105ea20f4 */ panic!("kuna: unstructured goto to label_105ea20f4");
            }
            v37 = 0x26 as *mut [u8; 16];
            v21._0_8_ = 0x1091e2bc7;
            if (v52 as i64) < 0 {
              v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb as *mut [u8; 16];
              v7._0_8_ = v21 as [u8; 8];
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v22,0x109436771,v7);
              v77 = (v95 as u64) as *mut [u8; 16];
              v75 = CONCAT44(v96,v22) as *mut [u8; 16];
              v73 = CONCAT44(v97,v26) as *mut [u8; 16];
              v9._4_4_ = v99;
              v9._0_4_ = v98;
              v9._8_8_ = v100 as u64;
              v79._8_8_ = v27 as u64;
              v79._0_8_ = v101 as u64;
              v72 = v102;
              v74 = v103._0_8_ as *mut [u8; 16];
              v76 = ((v95 >> 8) as u64) as *mut [u8; 16];
              v70 = 0x2 as *mut [u8; 16];
              /* kuna: unstructured goto to label_105ea1c84 */ panic!("kuna: unstructured goto to label_105ea1c84");
            }
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEEBa_(&mut v17,&mut v20,0x1091eb90b as *mut u8,0xb);
            if CONCAT44(v95,v17) == 2 {
// label_105ea1c0c:
              v75 = CONCAT44(v96,v22) as *mut [u8; 16];
              /* kuna: unstructured goto to label_105ea1c14 */ panic!("kuna: unstructured goto to label_105ea1c14");
            }
            if CONCAT44(v95,v17) == 1 {
              v59 = CONCAT44(v96,v22);
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEEBa_(&mut v17,&mut v20,0x1091eb916 as *mut u8,0xf);
              if CONCAT44(v95,v17) == 2 {
                /* kuna: unstructured goto to label_105ea1c0c */ panic!("kuna: unstructured goto to label_105ea1c0c");
              }
              if CONCAT44(v95,v17) != 1 { // branch-flip
                __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs0_0Bb_(&mut v17);
                v78 = (v17 as u64) as *mut [u8; 16];
                v77 = (v95 as u64) as *mut [u8; 16];
                v75 = CONCAT44(v96,v22) as *mut [u8; 16];
                v73 = CONCAT44(v97,v26) as *mut [u8; 16];
                v9._4_4_ = v99;
                v9._0_4_ = v98;
                v9._8_8_ = v100 as u64;
                v79._8_8_ = v27 as u64;
                v79._0_8_ = v101 as u64;
                v72 = v102;
                v74 = v103._0_8_ as *mut [u8; 16];
                v76 = ((v95 >> 8) as u64) as *mut [u8; 16];
                v61 = 0xfffffffffffffffe;
              }
              else {
                v44 = CONCAT44(v96,v22) as *mut [u8; 16];
                __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&mut v17,a4,a5);
                v78 = (v17 as u64) as *mut [u8; 16];
                if v17 != 0xffffffff { // branch-flip
                  v76 = (v95._1_3_ as u64) as *mut [u8; 16];
                  v75 = CONCAT44(v96,v22) as *mut [u8; 16];
                  v73 = CONCAT44(v97,v26) as *mut [u8; 16];
                  v9._4_4_ = v99;
                  v9._0_4_ = v98;
                  v9._8_8_ = v100 as u64;
                  v79._8_8_ = v27 as u64;
                  v79._0_8_ = v101 as u64;
                  v72 = v102;
                  v74 = v103._0_8_ as *mut [u8; 16];
                  v61 = 0xfffffffffffffffe;
                  v77 = ((v95 as u8) as u64) as *mut [u8; 16];
                }
                else {
                  if v95 & 1 == 0 {
                    v95 = 0;
                    v17 = 1;
                    v96 = ((v24[0xe] as u64) >> 0x20) as u32;
                    v22 = v24[0xe] as u32;
                    v100 = 0x1 as *mut [u8; 16];
                    v103._8_8_ = v44 as u64;
                    v103._0_8_ = 1;
                    v101 = v59 as *mut u8;
                    __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(v7,a4 + 0x88,0x1091eb925 as *mut u8,0x1b1,&mut v17,3,1);
                    if v7._0_8_ != 0xffffffffffffffff { // branch-flip
                      v14._8_8_ = v121 as u64;
                      v14._0_8_ = v41 as u64;
                      v120 = v122;
                      v31 = v7._0_8_ as *mut *mut u8;
                      v119 = v43 as *mut *const ();
                      __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_11QueryResult10into_first(&mut v30,&mut v31);
                      if v30 != 0xffffffffffffffff as *mut u8 {
                        v37 = v116 as *mut [u8; 16];
                        v21._0_8_ = v30 as [u8; 8];
                        v8._0_16_ = v117._0_16_;
                        v108 = v118;
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&mut v17,3);
                        v4._0_16_ = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v21,0x1091dee26,0xf);
                        v78 = SUB168(v4._0_16_,8);
                        v75 = v78; // branch-flip
                        if SUB168(v4._0_16_,0) & 1 != 0 {
// label_105ea2494:
                          v70 = 0xa as *mut [u8; 16];
                        }
                        else {
                          v4._0_16_ = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v21,0x1091de144,0xd);
                          v75 = SUB168(v4._0_16_,8);
                          if SUB168(v4._0_16_,0) & 1 != 0 {
                            /* kuna: unstructured goto to label_105ea2494 */ panic!("kuna: unstructured goto to label_105ea2494");
                          }
                          if v44 != v75 { // branch-flip
                            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                            v73 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x41,1) as *mut [u8; 16];
                            if v73 == core::ptr::null_mut__ {
                              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x41); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                            }
                            v73[4][0] = 0x79;
                            *(*v73 as *mut u64) = s_1091eab8f._3937_8_;
                            *(&mut (*v73)[8] as *mut u64) = s_1091eab8f._3945_8_;
                            *(v73[1] as *mut u64) = s_1091eab8f._3953_8_;
                            *(&mut v73[1][8] as *mut u64) = s_1091eab8f._3961_8_;
                            *(v73[2] as *mut u64) = s_1091eab8f._3969_8_;
                            *(&mut v73[2][8] as *mut u64) = s_1091eab8f._3977_8_;
                            *(v73[3] as *mut u64) = s_1091eab8f._3985_8_;
                            *(&mut v73[3][8] as *mut u64) = s_1091eab8f._3993_8_;
                            v9._8_8_ = SUB168(v12._0_16_,8);
                            v9._0_8_ = 0x41;
                            v70 = 0x2 as *mut [u8; 16];
                            v75 = 0x41 as *mut [u8; 16];
                          }
                          else {
                            v48 = v44 as i64 + (1 - v78 as i64);
                            if 0 <= v48 { // branch-flip
                              __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_16HistoryInterning15decode_delta_id(&mut v17,&mut v24[2],v59,v44);
                              v62 = v24;
                              if v17 == 0xffffffff {
                                v34._4_4_ = v96;
                                v34._0_4_ = v22;
                                v34._12_4_ = v97;
                                v34._8_4_ = v26;
                                v11._4_4_ = v99;
                                v11._0_4_ = v98;
                                v11._8_8_ = v100 as u64;
                                __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getNtNtCshxvaOLs88l5_5alloc6string6StringEBa_(&mut v35,v21,0x1091ebad6 as *mut u8,0x1a);
                                v58 = v35;
                                if v35 != -1 { // branch-flip
                                  v3 = v94;
                                  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend19decode_version_text(&mut v17,&mut v62[2],v94,v10._0_8_);
                                  v16 = v101;
                                  v70 = (v17 as u64) as *mut [u8; 16];
                                  if v17 != 0xffffffff {
                                    v77 = (v95 as u64) as *mut [u8; 16];
                                    v75 = CONCAT44(v96,v22) as *mut [u8; 16];
                                    v73 = CONCAT44(v97,v26) as *mut [u8; 16];
                                    v79._8_8_ = v27 as u64;
                                    v79._0_8_ = v101 as u64;
                                    v9._4_4_ = v99;
                                    v9._0_4_ = v98;
                                    v9._8_8_ = v100 as u64;
                                    v72 = v102;
                                    v74 = v103._0_8_ as *mut [u8; 16];
                                    v76 = ((v95 >> 8) as u64) as *mut [u8; 16];
                                    if v58 != 0 {
                                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v58,1);
                                    }
                                    /* kuna: unstructured goto to label_105ea249c */ panic!("kuna: unstructured goto to label_105ea249c");
                                  }
                                  v7._4_4_ = v96;
                                  v7._0_4_ = v22;
                                  v43._4_4_ = v97;
                                  v43._0_4_ = v26;
                                  v41 = CONCAT44(v99,v98) as *mut [u8; 16];
                                  v121 = v100;
                                  v122 = v101 as u64;
                                  if v58 != 0 {
                                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v58,1);
                                  }
                                  __RNvNtCs3D23YHuNlAj_7deltadb7history33encode_history_delta_batch_prefix(&mut v17,v34,v7,v48);
                                  v3 = CONCAT44(v95,v17) as *mut [u8; 16];
                                  v57 = CONCAT44(v96,v22) as *mut [u8; 16];
                                  if v3 != 0xffffffffffffffff as *mut [u8; 16] {
                                    v71 = CONCAT44(v97,v26) as *mut [u8; 16];
                                    if 2 <= v16 {
                                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._0_8_,(v16 as i64) << 5,8);
                                    }
                                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(v21);
                                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&mut v20);
                                    v48 = *v24;
                                    *v24 = v48 + -1;
                                    LORelease();
                                    if v48 == 1 {
                                      DataMemoryBarrier(2,1);
                                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&mut v24);
                                    }
                                    v77 = ((v78 as u64) >> 0x20) as *mut [u8; 16];
                                    v76 = ((v78 as u64) >> 0x28) as *mut [u8; 16];
                                    v69._8_8_ = v44 as u64;
                                    v69._0_8_ = v59;
                                    v61 = 1;
                                    v75 = core::ptr::null_mut__;
                                    v72 = v52;
                                    v74 = v3;
                                    /* kuna: unstructured goto to label_105ea1880 */ panic!("kuna: unstructured goto to label_105ea1880");
                                  }
                                  v75 = v57;
                                  if 2 <= v16 {
                                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._0_8_,(v16 as i64) << 5,8);
                                  }
                                }
                                else {
                                  v75 = v94;
                                }
                                v70 = 0xa as *mut [u8; 16];
                                /* kuna: unstructured goto to label_105ea249c */ panic!("kuna: unstructured goto to label_105ea249c");
                              }
                            }
                            else {
                              __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs4_0Bb_(&mut v17);
                            }
                            v70 = (v17 as u64) as *mut [u8; 16];
                            v77 = (v95 as u64) as *mut [u8; 16];
                            v75 = CONCAT44(v96,v22) as *mut [u8; 16];
                            v73 = CONCAT44(v97,v26) as *mut [u8; 16];
                            v9._4_4_ = v99;
                            v9._0_4_ = v98;
                            v9._8_8_ = v100 as u64;
                            v79._8_8_ = v27 as u64;
                            v79._0_8_ = v101 as u64;
                            v72 = v102;
                            v74 = v103._0_8_ as *mut [u8; 16];
                            v76 = ((v95 >> 8) as u64) as *mut [u8; 16];
                          }
                        }
// label_105ea249c:
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(v21);
                        /* kuna: unstructured goto to label_105ea1c84 */ panic!("kuna: unstructured goto to label_105ea1c84");
                      }
                      __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs3_0Bb_(v7);
                      v70 = ZEXT48(v7._0_4_) as *mut [u8; 16];
                      v77 = ((v7._4_4_ as u32) as u64) as *mut [u8; 16];
                      v9._8_8_ = v122;
                      v9._0_8_ = v121 as u64;
                      v79._8_8_ = v42 as u64;
                      v79._0_8_ = v123 as u64;
                      v72 = v124;
                      v73 = v41;
                      v74 = v125;
                      v76 = (((v7._4_4_ as u32) >> 8) as u64) as *mut [u8; 16];
                      v75 = v43;
                    }
                    else {
                      v70 = 0xa as *mut [u8; 16];
                      v75 = v43;
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&mut v17,3);
                    /* kuna: unstructured goto to label_105ea1c84 */ panic!("kuna: unstructured goto to label_105ea1c84");
                  }
                  __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_16HistoryInterning15decode_delta_id(&mut v17,&mut v24[2],v59,v44);
                  v78 = (v17 as u64) as *mut [u8; 16];
                  if v17 != 0xffffffff { // branch-flip
                    v77 = (v95 as u64) as *mut [u8; 16];
                    v75 = CONCAT44(v96,v22) as *mut [u8; 16];
                    v73 = CONCAT44(v97,v26) as *mut [u8; 16];
                    v9._4_4_ = v99;
                    v9._0_4_ = v98;
                    v9._8_8_ = v100 as u64;
                    v79._8_8_ = v27 as u64;
                    v79._0_8_ = v101 as u64;
                    v72 = v102;
                    v74 = v103._0_8_ as *mut [u8; 16];
                    v76 = ((v95 >> 8) as u64) as *mut [u8; 16];
                    v61 = 0xfffffffffffffffe;
                  }
                  else {
                    v35 = CONCAT44(v96,v22);
                    v94 = CONCAT44(v97,v26) as *mut [u8; 16];
                    v10._4_4_ = v99;
                    v10._0_4_ = v98;
                    v10._8_8_ = v100 as u64;
                    v95 = (a4 + 0x88 >> 0x20) as u32;
                    v17 = (a4 + 0x88) as u32;
                    v96 = 1;
                    v22 = 0x993e048;
                    v97 = ((&mut v24[2] as u64) >> 0x20) as u32;
                    v26 = SUB84(&mut v24[2],0);
                    v99 = 0;
                    v98 = 0;
                    v107 = 0;
                    v101 = core::ptr::null_mut__;
                    v27 = core::ptr::null_mut__;
                    v103._0_16_ = ZEXT816(0);
                    v28._8_8_ = 0;
                    v104 = 0;
                    v29 = core::ptr::null_mut__;
                    v106 = 0;
                    v4._0_16_ = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader10owning_run(&mut v17,&mut v35);
                    v44 = SUB168(v4._0_16_,8);
                    if SUB168(v4._0_16_,0) != 1 { // branch-flip
                      if v44 != core::ptr::null_mut__ { // branch-flip
                        v4._0_16_ = __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB2_9StoredRun5start(v44);
                        v75 = SUB168(v4._0_16_,8);
                        if SUB168(v4._0_16_,0) & 1 != 0 { // branch-flip
                          v78 = 0xa as *mut [u8; 16];
                          v61 = -2 as [u8; 8];
                        }
                        else {
                          __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7history9delta_runNtB4_21HistoryDeltaRunHeader14batch_prefixes(v7,&mut v44[1]);
                          if v7._0_8_ != 0xffffffffffffffff {
                            v36 = v7._0_8_ as i64;
                            v112 = v43;
                            v113 = v41;
                            v4._0_16_ = __RNvXs1c_NtCshxvaOLs88l5_5alloc4syncINtB6_3ArcSTyINtNtB8_3vec3VechEEEINtNtCs8Mbv00yxnRz_4core7convert4FromIBL_BI_EE4fromCs3D23YHuNlAj_7deltadb(&mut v36);
                            v110 = 0;
                            if (*(v44[2] as *mut i64) != 0 && (v48 = *(&mut v44[1][8] as *mut i64) + *(v44[2] as *mut i64) * 0x70, v48 != 0x70)) {
                              v110 = *((v48 + -0x30) as *mut u64);
                            }
                            v39 = v59 as *mut [u8; 16];
                            v8._0_8_ = SUB168(v4._0_16_,8) as [u8; 8];
                            v109 = 0;
                            v37 = SUB168(v4._0_16_,0) as *mut [u8; 16];
                            v21._0_8_ = 2;
                            v108 = v75;
                            v4._0_16_ = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtCs8Mbv00yxnRz_4core4cell4CellTyyEEE4withNCNvMNtNtBa_4hash6randomNtB1I_11RandomState3new0B21_ECs3D23YHuNlAj_7deltadb(0x10993c130);
                            v115 = SUB168(v4._0_16_,8);
                            v114 = SUB168(v4._0_16_,0);
                            v34._0_16_ = dat_10993c138;
                            v11._0_16_ = dat_10993c148;
                            __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunkB9_(v7,a4,a5,v21,v34);
                            if v7._0_4_ == 0xffffffff {
                              v44 = v41;
                              v74 = v43;
                              if v43 != 0xfffffffffffffffe as *mut [u8; 16] {
                                v71 = v121;
                                __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxINtNtCshxvaOLs88l5_5alloc4sync3ArcShEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v34);
                                v78 = v37;
                                v77 = ((v37 as u64) >> 0x20) as *mut [u8; 16];
                                v76 = ((v37 as u64) >> 0x28) as *mut [u8; 16];
                                v75 = v8._0_8_ as *mut [u8; 16];
                                v73 = v39;
                                v9._8_8_ = v109;
                                v9._0_8_ = v108 as u64;
                                v79._8_8_ = v111;
                                v79._0_8_ = v110;
                                v60 = v44;
                                v61 = v21._0_8_;
                                v72 = v52;
                                /* kuna: unstructured goto to label_105ea267c */ panic!("kuna: unstructured goto to label_105ea267c");
                              }
                              __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs2_0Bb_(v7);
                            }
                            v78 = (v7._0_4_ as u64) as *mut [u8; 16];
                            v77 = ((v7._4_4_ as u32) as u64) as *mut [u8; 16];
                            v79._8_8_ = v42 as u64;
                            v79._0_8_ = v123 as u64;
                            v9._8_8_ = v122;
                            v9._0_8_ = v121 as u64;
                            v72 = v124;
                            v73 = v41;
                            v74 = v125;
                            v76 = (((v7._4_4_ as u32) >> 8) as u64) as *mut [u8; 16];
                            v75 = v43;
                            __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxINtNtCshxvaOLs88l5_5alloc4sync3ArcShEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v34);
                            if v21._0_8_ == 2 {
                              v48 = *(*v37 as *mut i64);
                              *(*v37 as *mut i64) = v48 + -1;
                              LORelease();
                              if v48 == 1 {
                                DataMemoryBarrier(2,1);
                                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v37);
                              }
                            }
                            /* kuna: unstructured goto to label_105ea2678 */ panic!("kuna: unstructured goto to label_105ea2678");
                          }
                          v61 = 0xfffffffffffffffe;
                          v78 = 0xa as *mut [u8; 16];
                          v75 = v43;
                        }
                      }
                      else {
                        __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs1_0Bb_(v7);
                        v78 = ZEXT48(v7._0_4_) as *mut [u8; 16];
                        v77 = ((v7._4_4_ as u32) as u64) as *mut [u8; 16];
                        v9._8_8_ = v122;
                        v9._0_8_ = v121 as u64;
                        v79._8_8_ = v42 as u64;
                        v79._0_8_ = v123 as u64;
                        v72 = v124;
                        v73 = v41;
                        v74 = v125;
                        v76 = (((v7._4_4_ as u32) >> 8) as u64) as *mut [u8; 16];
                        v75 = v43;
// label_105ea2678:
                        v61 = -2 as [u8; 8];
                      }
                    }
                    else {
                      v78 = 0xa as *mut [u8; 16];
                      v61 = -2 as [u8; 8];
                      v75 = v44;
                    }
// label_105ea267c:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&mut v17);
                  }
                }
              }
              /* kuna: unstructured goto to label_105ea1c88 */ panic!("kuna: unstructured goto to label_105ea1c88");
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v73 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2c,1) as *mut [u8; 16];
            if v73 != core::ptr::null_mut__ {
              *(*v73 as *mut u64) = dat_1091defd4;
              *(&mut (*v73)[8] as *mut u64) = dat_1091defdc;
              *(v73[1] as *mut u64) = dat_1091defe4;
              *(&mut v73[1][8] as *mut u64) = CONCAT44(dat_1091deff0,dat_1091defec);
              *(&mut v73[1][0xc] as *mut u64) = CONCAT44(dat_1091deff4,dat_1091deff0);
              *(&mut v73[2][4] as *mut u64) = dat_1091deff8;
              v9._0_16_ = ZEXT816(0x2c);
              v61 = 0xfffffffffffffffe;
              v78 = 0x2 as *mut [u8; 16];
              v76 = core::ptr::null_mut__;
              v77 = 0x2 as *mut [u8; 16];
              v75 = 0x2c as *mut [u8; 16];
              /* kuna: unstructured goto to label_105ea1c88 */ panic!("kuna: unstructured goto to label_105ea1c88");
            }
            /* kuna: unstructured goto to label_105ea33f4 */ panic!("kuna: unstructured goto to label_105ea33f4");
          }
          v33 = &mut v32;
          v127 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          v44 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&mut v33) as *mut [u8; 16];
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v21);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v34);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&mut v20);
// label_105ea1f3c:
          v61 = 0xfffffffffffffffe;
          v78 = 0xa as *mut [u8; 16];
          v48 = *v24;
          *v24 = v48 + -1;
          LORelease();
          v75 = v44;
          v52 = v78;
// label_105ea20f4:
          if v48 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&mut v24);
          }
          v78 = v52;
          if v61 != 0xfffffffffffffffe {
            /* kuna: unstructured goto to label_105ea1cf4 */ panic!("kuna: unstructured goto to label_105ea1cf4");
          }
          v53 = v77 as u32;
        }
      }
      else {
// label_105ea3208:
        v95 = ((v7 as u64) >> 0x20) as u32;
        v17 = v7 as u32;
        v96 = 1;
        v22 = 0x62ff84c;
        v75 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&mut v17) as *mut [u8; 16];
// label_105ea322c:
        v52 = 0xa as *mut [u8; 16];
        v53 = v77 as u32;
      }
      *a0 = ((v53 & 0xff) as u64) << 0x20 | (v76 as i64) << 0x28 | v52 as u64 & 0xffffffff;
      a0[1] = v75 as u64;
      a0[2] = v73 as u64;
      *(&mut a0[3] as *mut [u8; 16]) = v12._0_16_;
      *(&mut a0[5] as *mut [u8; 16]) = v69._0_16_;
      a0[7] = v72 as u64;
      a0[8] = v74 as u64;
      /* kuna: unstructured goto to label_105ea3364 */ panic!("kuna: unstructured goto to label_105ea3364");
    }
    v61 = 0xffffffffffffffff;
    v57 = v60;
// label_105ea1880:
    v60 = v57;
// label_105ea18f8:
// label_105ea1cf4:
    v65 = &mut a6[0x10];
    if v61 != 0xffffffffffffffff {
      v51 = ((v77 as u32 & 0xff) as u64) << 0x20 | (v76 as i64) << 0x28;
      v43 = (v51 | v78 as u64 & 0xffffffff) as *mut [u8; 16];
      v7._0_8_ = v61;
      v41 = v75;
      v121 = v73;
      v123 = SUB168(v12._0_16_,8);
      v122 = SUB168(v12._0_16_,0);
      v124 = SUB168(v69._0_16_,8);
      v42 = SUB168(v69._0_16_,0);
      v37 = v60;
      v21._0_8_ = v74 as [u8; 8];
      v8._0_8_ = v71 as [u8; 8];
      v52 = *v65 as *mut [u8; 16];
      if v52 != 0xffffffffffffffff as *mut [u8; 16] { // branch-flip
        *v65 = &mut (*v52)[1] as u64;
        if v52 < v47 {
          v95 = ((v61 as u64) >> 0x20) as u32;
          v17 = v61 as u32;
          v96 = (v51 >> 0x20) as u32;
          v22 = SUB84(v78,0);
          v97 = ((v75 as u64) >> 0x20) as u32;
          v26 = SUB84(v75,0);
          v99 = ((v73 as u64) >> 0x20) as u32;
          v98 = SUB84(v73,0);
          v100 = v122 as *mut [u8; 16];
          v101 = v123;
          v27 = v42;
          v102 = v124;
          if (v18 != 0xffffffffffffffff && (v18 == 2)) {
            v48 = *v25;
            *v25 = v48 + -1;
            LORelease();
            if v48 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v25);
            }
          }
          v18 = CONCAT44(v95,v17);
          v4._8_4_ = v22;
          v4._0_8_ = v18;
          v4._12_4_ = v96;
          v80 = CONCAT44(v97,v26);
          v6._8_4_ = v98;
          v6._0_8_ = v80;
          v6._12_4_ = v99;
          v25 = SUB168(v4._0_16_,8);
          v40 = SUB168(v6._0_16_,8);
          v13._8_8_ = v102 as u64;
          v13._0_8_ = v27 as u64;
          v82 = v101;
          v81 = v100 as u64;
          if ((*a6 <= 1 && (a6[2] != 0xffffffffffffffff)) && (a6[2] == 2)) {
            v48 = *(a6[3] as *mut i64);
            *(a6[3] as *mut i64) = v48 + -1;
            LORelease();
            if v48 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut a6[3]);
            }
          }
          *a6 = 1;
          a6[1] = v72 as u64;
          a6[2] = CONCAT44(v95,v17);
          a6[3] = CONCAT44(v96,v22);
          a6[4] = CONCAT44(v97,v26);
          a6[5] = CONCAT44(v99,v98);
          a6[6] = v100 as u64;
          a6[7] = v101 as u64;
          a6[8] = v27 as u64;
          a6[9] = v102 as u64;
          a0[1] = v21._0_8_ as u64;
          a0[2] = v37 as u64;
          a0[3] = v8._0_8_ as u64;
// label_105ea2d68:
          *(a0 as *mut u32) = 0xffffffff;
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x42,1) as *mut u64;
        if v45 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x42);
// label_105ea33f4:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2c);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x41);
        }
        *(&mut v45[8] as *mut u16) = 0x6465;
        *v45 = dat_1091f8d57;
        v45[1] = dat_1091f8d5f;
        v45[2] = dat_1091f8d67;
        v45[3] = dat_1091f8d6f;
        *(&mut v45[4] as *mut [u8; 16]) = dat_1091f8d77;
        v45[6] = dat_1091f8d87;
        v45[7] = dat_1091f8d8f;
        *(a0 as *mut u32) = 2;
        a0[1] = 0x42;
        a0[2] = v45 as u64;
        a0[3] = 0x42;
        if v74 == 0xffffffffffffffff as *mut [u8; 16] {
          /* kuna: unstructured goto to label_105ea3318 */ panic!("kuna: unstructured goto to label_105ea3318");
        }
// label_105ea2dd0:
        if v74 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v74,1);
        }
      }
      else {
        v51 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091e347c,0x35);
        *(a0 as *mut u32) = 10;
        a0[1] = v51;
        if v74 != 0xffffffffffffffff as *mut [u8; 16] {
          /* kuna: unstructured goto to label_105ea2dd0 */ panic!("kuna: unstructured goto to label_105ea2dd0");
        }
// label_105ea3318:
        v48 = *(*v60 as *mut i64) + -1;
        *(*v60 as *mut i64) = v48;
        if v48 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v37);
        }
      }
      if v7._0_8_ == 2 {
        v48 = *(*v43 as *mut i64);
        *(*v43 as *mut i64) = v48 + -1;
        LORelease();
        if v48 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v43);
        }
      }
      /* kuna: unstructured goto to label_105ea3364 */ panic!("kuna: unstructured goto to label_105ea3364");
    }
    if *v65 as *mut [u8; 16] != v47 {
      v95 = ((v65 as u64) >> 0x20) as u32;
      v17 = v65 as u32;
      v96 = 1;
      v22 = 0x6d3c274;
      v97 = ((v55 as u64) >> 0x20) as u32;
      v26 = SUB84(v55,0);
      v99 = 1;
      v98 = 0x6d3c274;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v38,0x10935cb91,&mut v17);
      v22 = ((v38 as u64) >> 0x20) as u32;
      v95 = v38 as u32;
      v26 = ((v85 as u64) >> 0x20) as u32;
      v96 = v85 as u32;
      v98 = ((v86 as u64) >> 0x20) as u32;
      v97 = v86 as u32;
      *(a0 as *mut u32) = 2;
      *((a0 as i64 + 4) as *mut u64) = CONCAT44(v95,v17);
      *((a0 as i64 + 0xc) as *mut u64) = CONCAT44(v96,v22);
      v5._8_4_ = v97;
      v5._0_8_ = v85;
      v5._12_4_ = v98;
      *(&mut a0[2] as *mut [u8; 16]) = v5._0_16_;
// label_105ea3364:
      if (v18 != 0xffffffffffffffff && (v18 == 2)) {
        v48 = *v25;
        *v25 = v48 + -1;
        LORelease();
        if v48 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v25);
        }
      }
      return;
    }
    v59 = a6[0xd];
    if v59 != 0 {
      v62 = a6[10] as *mut i64;
      v66 = &mut v62[1];
      v48 = *v62;
      v64 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
      loop {
        while v64 == 0 {
          v50 = &mut v66[1];
          v48 = *v66;
          v62 = &mut v62[-0x18];
          v64 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
          v66 = v50;
        }
        v63 = (v64 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v64 >> 7 & 0xff00ff00ff00ff) << 8;
        v63 = (v63 & 0xffff0000ffff0000) >> 0x10 | (v63 & 0xffff0000ffff) << 0x10;
        v50 = v62[-(((LZCOUNT(v63 >> 0x20 | v63 << 0x20) as u64) >> 3) as i32) as i64 * 3 + -2] as *mut i64;
        v48 = *v50;
        *v50 = v48 + -1;
        LORelease();
        if v48 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v62[-(((LZCOUNT(v63 >> 0x20 | v63 << 0x20) as u64) >> 3) as i32) as i64 * 3 + -2]);
        }
        v64 = v64 - 1 & v64;
        v59 -= 1;
        if !(v59 != 0) {
          break;
        }
      }
      v59 = a6[0xb];
      if v59 != 0 { // branch-flip
        _quirks_memset_memset(a6[10],0xff,v59 + 9);
        if 8 <= v59 {
          v59 = (v59 + 1 >> 3) * 7;
        }
      }
      else {
        v59 = 0;
      }
      a6[0xc] = v59;
      a6[0xd] = 0;
    }
    if ((*a6 <= 1 && (a6[2] != 0xffffffffffffffff)) && (a6[2] == 2)) {
      v48 = *(a6[3] as *mut i64);
      *(a6[3] as *mut i64) = v48 + -1;
      LORelease();
      if v48 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut a6[3]);
      }
    }
    *a6 = 4;
    if (v18 != 0xffffffffffffffff && (v18 == 2)) {
      v48 = *v25;
      *v25 = v48 + -1;
      LORelease();
      if v48 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v25);
      }
    }
  }
}
