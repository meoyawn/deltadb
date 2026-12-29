// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105cc2d10
// Symbol: __RNvMsC_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8DiskScan11refresh_dir
// Demangled: <deltadb::worktree::DiskScan>::refresh_dir

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsC_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8DiskScan11refresh_dir(mut a0: *mut i64, mut a1: *mut [u8; 16], mut a2: u64, mut a3: u64, mut a4: *mut ()) // return-dupe x4
{
  let mut v1: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x1d0 | x1 | x14 | x19 | x21 | x24 | x8
  let mut v2: u32; // stack - 0x2b4 | w0 | w8
  let mut v3: u64; // q0 | ram 0x106fe70f8 | stack - 0x288 | x20
  let mut v4: *mut i64; // x27
  let mut v5: u8; // w19
  let mut v6: u64; // tmp
  let mut v7: *mut u8; // tmp
  let mut v8: [u8; 16]; // q0 | stack - 0x108 | stack - 0x110 | stack - 0x178 | stack - 0x1a1 | stack - 0x1a7 | stack - 0x1a8 | stack - 0xd8 | w12 | w8 | x1:x0
  let mut v9: [u8; 16]; // q0 | stack - 0x110 | stack - 0x1a1 | stack - 0x1a7 | stack - 0x1a8 | w8
  let mut v10: [u8; 16]; // q0 | stack - 0x108 | stack - 0x1a1 | stack - 0x1a7 | stack - 0x1a8 | stack - 0xe8
  let mut v11: [u8; 16]; // q0 | stack - 0x140 | stack - 0x197 | stack - 0x198 | stack - 0x199
  let mut v12: [u8; 16]; // q1 | stack - 0x100 | stack - 0x168 | stack - 0x191 | stack - 0x197 | stack - 0x198 | stack - 0xf8 | x1:x0
  let mut v13: [u8; 16]; // q1 | stack - 0x100 | stack - 0x191 | stack - 0x197 | stack - 0x198
  let mut v14: [u8; 16]; // q0 | stack - 0x177 | stack - 0x178
  let mut v15: [u8; 16]; // q0 | stack - 0x177 | stack - 0x178 | stack - 0xe8
  let mut v16: [u8; 16]; // q0 | stack - 0x177 | stack - 0x178
  let mut v17: [u8; 16]; // q1 | stack - 0x167 | stack - 0x168 | stack - 0xf0
  let mut v18: [u8; 16]; // d0 | q0 | q1 | stack - 0x100 | stack - 0x167 | stack - 0x168 | stack - 0x16f | stack - 0x170 | stack - 0x199 | stack - 0x19f | stack - 0x1a0 | stack - 0xd8
  let mut v19: [u8; 16]; // q0 | stack - 0x107 | stack - 0x108
  let mut v20: [u8; 16]; // q0 | stack - 0x107 | stack - 0x108 | stack - 0x250 | x19 | x25 | x8
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x107 | stack - 0x108 | stack - 0x130 | stack - 0xff
  let mut v22: [u8; 16]; // q0 | stack - 0xec | stack - 0xf0
  let mut v23: u64; // d8 | ram 0x1091d77d8
  let mut v24: u8; // stack - 0x1d7 | w23
  let mut v25: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x100 | stack - 0x110 | stack - 0x158 | stack - 0x180 | stack - 0x1b0 | stack - 0x240 | stack - 0x250 | stack - 0x278 | x10 | x11 | x21 | x22 | x24 | x25 | x8 | x9
  let mut v26: i64; // q0 | stack - 0x108 | stack - 0x1f0 | x10 | x8 | x9
  let mut v27: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d0 | x11 | x14 | x19 | x21 | x22 | x23 | x8 | x9
  let mut v28: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x107 | stack - 0x110 | stack - 0x14f | stack - 0x180 | stack - 0x1b0 | x0 | x10 | x11 | x13 | x8 | x9
  let mut v29: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x180 | stack - 0x1b0 | x11 | x9
  let mut v30: [u64; 2]; // stack - 0x120
  let mut v31: [u8; 17]; // stack - 0x91
  let mut v32: *mut i64; // stack - 0x1c0 | x0 | x24 | x25 | x8
  let mut v33: u8; // stack - 0x1f8
  let mut v34: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x110 | stack - 0x158 | x22
  let mut v35: i64; // d1 | tmp_ldxn | x12 | x15 | x21
  let mut v36: *mut *mut *mut *mut *mut *mut i64; // tmp_ldxn | x8 | x9
  let mut v37: i64; // tmp_ldxn | x22 | x26 | x8
  let mut v38: i32; // w0
  let mut v39: u32; // stack - 0x2b4 | w0
  let mut v40: i64; // stack - 0x108 | stack - 0x1a0 | stack - 0x1f8 | tmp_ldxn | x0 | x1 | x11 | x12 | x16 | x17 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x3 | x8
  let mut v41: *mut i64; // x0
  let mut v42: *mut i64; // stack - 0x1c0 | x0 | x24 | x25 | x26 | x8
  let mut v43: u64; // x1 | x16
  let mut v44: u8; // b0 | b1 | b9 | d0 | d9 | h0 | h9 | s0 | s9 | stack - 0x108 | stack - 0x150 | w17 | w19 | w8
  let mut v45: i64; // stack - 0x2b0 | x0 | x12 | x16 | x19 | x23 | x25 | x8
  let mut v46: *mut [u8; 16]; // x8
  let mut v47: *mut *const (); // pc | x8
  let mut v48: *mut u64; // stack - 0x290 | x19 | x8 | x9
  let mut v49: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x100 | stack - 0x110 | stack - 0x158 | stack - 0x1d0 | stack - 0x240 | x1 | x10 | x14 | x19 | x21 | x22 | x23 | x25 | x8
  let mut v50: *mut i64; // stack - 0x270 | x11 | x19 | x24 | x28
  let mut v51: u8; // b0 | d0 | h0 | h1 | s0 | stack - 0x1d8 | w12 | w19
  let mut v52: u64; // d2 | stack - 0x1b8 | x10 | x11 | x13 | x14 | x2 | x22 | x24 | x26 | x9
  let mut v53: u64; // stack - 0x1c8 | x0 | x13 | x14 | x15 | x22 | x24 | x26 | x9
  let mut v54: u8; // b0 | d0 | h0 | s0 | w14
  let mut v55: u64; // d2 | q0 | stack - 0x199 | stack - 0x1b8 | stack - 0x1c8 | stack - 0xf0 | x1 | x14 | x15 | x19 | x22 | x23 | x24 | x25
  let mut v56: u64; // d0 | ram 0x106fe70f0 | stack - 0x290 | x19
  let mut v57: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x100 | stack - 0x110 | stack - 0x240 | stack - 0x278 | x10 | x20 | x21 | x25 | x8 | x9
  let mut v58: bool; // w22
  let mut v59: *mut i64; // stack - 0x270 | stack - 0x2a0 | x24 | x28
  let mut v60: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | ram 0x1073976d0 | stack - 0x100 | stack - 0x110 | stack - 0x240 | stack - 0x2a0 | x10 | x25 | x8
  let mut v61: *mut i64; // stack - 0x1c0 | stack - 0x270 | stack - 0x2a0 | x0 | x24 | x25 | x26 | x28 | x8
  let mut v62: u64; // q0 | ram 0x1073976d8 | stack - 0x298 | x0 | x20 | x27 | x8
  let mut v63: i64; // tmp_ldxn | x13 | x19 | x20 | x21 | x24 | x28 | x8 | x9
  let mut v64: u64; // q0 | stack - 0x1a8
  let mut v65: u64; // d0 | d1 | d10 | stack - 0x168 | stack - 0x1a1 | stack - 0x248 | stack - 0x280 | stack - 0xf8 | x21 | x25 | x8
  let mut v66: u8; // s1
  let mut v67: u8; // s1
  let mut v68: u8; // d1
  let mut v69: u8; // d1
  let mut v70: u8; // d1
  let mut v71: u8; // d1
  let mut v72: i64; // q1
  let mut v73: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x2a8 | x11 | x8
  let mut v74: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x100 | stack - 0x110 | stack - 0x240 | x10 | x20 | x25 | x8
  let mut v75: [u8; 16]; // q0 | stack - 0x1f0 | stack - 0x230
  let mut v76: i64; // d1 | stack - 0x1e0 | stack - 0x220
  let mut v77: i64; // q1 | stack - 0x218
  let mut v78: [u8; 16]; // d0 | q0 | q2 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x210 | x1 | x8
  let mut v79: [u8; 7]; // stack - 0x1f7
  let mut v80: u64; // d1 | stack - 0x100 | stack - 0x1e8
  let mut v81: i64; // d1 | q1 | stack - 0x1e0 | stack - 0x220 | stack - 0xf8
  let mut v82: u8; // stack - 0x1d8 | w19
  let mut v83: u8; // stack - 0x1d7 | w23
  let mut v84: [u8; 6]; // stack - 0x1d6
  let mut v85: u64; // q0 | stack - 0x1c8 | stack - 0x208 | x1 | x19 | x2 | x22 | x23 | x24 | x3 | x5 | x8 | x9
  let mut v86: u64; // stack - 0x1b8 | x1 | x22 | x26 | x4
  let mut v87: u8; // stack - 0x100 | stack - 0x108 | stack - 0x178 | stack - 0x1a8 | w12 | w8
  let mut v88: [u8; 6]; // stack - 0x1a7
  let mut v89: u8; // stack - 0x1a1 | stack - 0xf8
  let mut v90: u8; // stack - 0x100 | stack - 0x170 | stack - 0x1a0
  let mut v91: [u8; 6]; // stack - 0x19f
  let mut v92: u8; // stack - 0x199
  let mut v93: u8; // stack - 0x168 | stack - 0x198 | stack - 0xf8
  let mut v94: [u8; 6]; // stack - 0x197
  let mut v95: u8; // stack - 0x191
  let mut v96: u64; // q0 | stack - 0x160 | stack - 0x190 | stack - 0xf0 | x11 | x8
  let mut v97: u8; // stack - 0x108 | stack - 0x178 | stack - 0x1a8 | w12 | w8
  let mut v98: [u8; 7]; // stack - 0x107 | stack - 0x177
  let mut v99: u8; // stack - 0x100 | stack - 0x170 | stack - 0x1a0
  let mut v100: [u8; 7]; // stack - 0x16f | stack - 0xff
  let mut v101: u8; // stack - 0x168 | stack - 0x198 | stack - 0xf8
  let mut v102: [u8; 7]; // stack - 0x167
  let mut v103: u64; // q0 | stack - 0x160 | stack - 0x190 | stack - 0xf0 | x11 | x8 | x9
  let mut v104: u8; // stack - 0x108 | stack - 0x150 | w19
  let mut v105: [u8; 7]; // stack - 0x14f
  let mut v106: u8; // stack - 0x148
  let mut v107: [u8; 7]; // stack - 0x147
  let mut v108: u8; // stack - 0x140 | stack - 0x1a1
  let mut v109: [u8; 7]; // stack - 0x13f
  let mut v110: i64; // stack - 0x138 | stack - 0xf0 | x8 | x9
  let mut v111: u8; // stack - 0x108 | stack - 0x150 | stack - 0x178 | stack - 0x1a8 | w12 | w19 | w8
  let mut v112: [u8; 7]; // stack - 0x107 | stack - 0x14f | stack - 0x177
  let mut v113: u8; // stack - 0x100 | stack - 0x148 | stack - 0x170 | stack - 0x1a0
  let mut v114: [u8; 7]; // stack - 0x147 | stack - 0x16f | stack - 0xff
  let mut v115: u8; // stack - 0x140 | stack - 0x168 | stack - 0x178 | stack - 0x198 | stack - 0x1a1 | stack - 0xf8
  let mut v116: u32; // stack - 0xf7 | w21 | w4
  let mut v117: [u8; 3]; // stack - 0xf3
  let mut v118: i32; // stack - 0xf0 | w10 | w14
  let mut v119: u32; // stack - 0xec
  let mut v120: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | ram 0x1073976d0 | stack - 0x110 | stack - 0x180 | stack - 0x1b0 | stack - 0x1d0 | stack - 0x2a0 | stack - 0xe8 | x11 | x21 | x8 | x9
  let mut v121: u64; // d0 | q0 | ram 0x1073976d8 | stack - 0x160 | stack - 0x1c8 | stack - 0x298 | stack - 0xe0 | x19 | x5 | x8 | x9
  let mut v122: u64; // d8 | q0 | ram 0x1091d77d8 | stack - 0x160 | stack - 0xc8 | x8
  let mut v123: u64; // stack - 0xc0
  let mut v124: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xb8 | x8
  let mut v125: *mut u64; // stack - 0xb0 | x8
  let mut v126: u64; // stack - 0xa8
  
  v8._0_16_ = *a1;
  v12._0_16_ = a1[1];
  v112 = SUB167(v8._0_16_,9);
  v111 = SUB161(v8._0_16_,8);
  v25 = SUB168(v8._0_16_,0);
  v117 = SUB163(v12._0_16_,0xd);
  v116 = SUB164(v12._0_16_,9);
  v115 = SUB161(v12._0_16_,8);
  v114 = SUB167(v12._0_16_,1);
  v113 = SUB161(v12._0_16_,0);
  v119 = ((*(a1[2] as *mut u64) as u64) >> 0x20) as u32;
  v118 = *(a1[2] as *mut u64) as i32;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut a0[0x1c],&mut v25);
  (**((a0[0x10] + 0x80) as *mut *mut *const ()))(&mut v25,a0[0xf],a2,a3);
  v57 = v25;
  v59 = CONCAT71(v112,v111) as *mut i64;
  if v25 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
    v56 = 0;
    v60 = *((a4 as i64 + 0x10) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
    v62 = v60 as i64 * 8;
    v61 = v59;
    if ((v60 as u64) >> 0x3d == 0 && (v62 <= 0x7ffffffffffffff8)) {
      v37 = CONCAT71(v114,v113);
      v61 = a0[0xf] as *mut i64;
      v48 = a0[0x21] as *mut u64;
      v3 = *((a0[0x10] + 0x98) as *mut u64);
      v65 = *((a0[0x10] + 0xa0) as *mut u64);
      if v62 == 0 {
        v40 = 8;
// label_105cc2eac:
        v112 = ((v40 as u64) >> 8) as [u8; 7];
        v111 = v40 as u8;
        v114 = ((v60 as u64) >> 8) as [u8; 7];
        v113 = v60 as u8;
        v40 = v37 * 0x38;
        v50 = v59;
        v25 = v60;
        if v37 == 0 {
          v20[8] = v111;
          v20._0_8_ = v60 as u64;
          v20._9_7_ = v112;
          v74 = v60;
// label_105cc4108:
          v62 = &mut v59[v37 * 7] as i64 - v50 as i64;
          if v62 != 0 {
            v62 /= 0x38;
            v50 = &mut v50[5];
            loop {
              v37 = *(*v50 as *mut i64);
              *(*v50 as *mut i64) = v37 + -1;
              LORelease();
              if v37 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v50);
              }
              v50 = &mut v50[7];
              v62 -= 1;
              if !(v62 != 0) {
                break;
              }
            }
          }
// label_105cc4164:
          if v57 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v57 as i64 * 0x38,8);
          }
          if v74 != core::ptr::null_mut__ {
            v48 = v20._8_8_ as *mut u64;
            v57 = v74;
            loop {
              v37 = *(*v48 as *mut i64);
              *(*v48 as *mut i64) = v37 + -1;
              LORelease();
              if v37 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs8EAXO0pmA5V_6ignore9gitignore9GitignoreE9drop_slowBK_(v48);
              }
              v48 = &mut v48[1];
              v57 = (v57 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
              if !(v57 != core::ptr::null_mut__) {
                break;
              }
            }
          }
          if v20._0_8_ == 0 {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20._8_8_,v20._0_8_ << 3,8);
          return;
        }
        v42 = &mut v59[6];
        loop {
          if *((v42 as i64 + -0xf) as *mut u8) == 0x1 {
            v4 = v42[-1] as *mut i64;
            v63 = *v42;
            v8._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(&mut v4[2],v63);
            v41 = SUB168(v8._0_16_,0);
            if (v41 != core::ptr::null_mut__ && SUB168(v8._0_16_,8) == 10 && (*v41 == 0x6f6e67697469672e && *(&mut v41[1] as *mut i16) == 0x6572)) {
              v40 = *v4;
              *v4 = v40 + 1;
              if v40 < 0 {
                (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))(); // jump-as-call, return-dupe
                return;
              }
              __RNvMsy_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_15DiskIgnoreStack13add_gitignore(&mut v25,v61,v3,v65,a2,a3,v4,v63,&mut a0[0x14],*v48);
              break;
            }
          }
          v42 = &mut v42[7];
          v40 -= 0x38;
          if !(v40 != 0) {
            break;
          }
        }
        v23 = dat_1091d77d8;
        v62 = dat_1073976d8;
        v60 = dat_1073976d0;
        v3 = dat_106fe70f8;
        v56 = dat_106fe70f0;
        v20._9_7_ = v112;
        v20[8] = v111;
        v20._0_8_ = v25 as u64;
        v74 = CONCAT71(v114,v113) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_105cc2fe0:
        v40 = *v50;
        v75._0_16_ = *(&mut v50[1] as *mut [u8; 16]);
        v76 = v50[3];
        v77 = v50[4];
        v78._0_16_ = *(&mut v50[5] as *mut [u8; 16]);
        v50 = &mut v50[7];
        if v40 != 2 {
          v79 = ((v40 as u64) >> 8) as [u8; 7];
          v33 = v40 as u8;
          v27 = v78._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
          v85 = v78._8_8_;
          v80 = SUB168(v75._0_16_,8);
          v26 = SUB168(v75._0_16_,0);
          v84 = ((v77 as u64) >> 0x10) as [u8; 6];
          v83 = ((v77 as u64) >> 8) as u8;
          v82 = v77 as u8;
          v81 = v76;
          v8._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name((v78._0_8_ + 0x10) as *mut *mut *mut *mut *mut *mut *mut i64,v78._8_8_);
          v55 = SUB168(v8._0_16_,8);
          if SUB168(v8._0_16_,0) == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105cc3714 */ panic!("kuna: unstructured goto to label_105cc3714");
          }
          v12._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v55);
          v40 = SUB168(v12._0_16_,8);
          v61 = SUB168(v12._0_16_,0);
          if v40 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,v61) as *mut i64;
            if v42 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105cc426c */ panic!("kuna: unstructured goto to label_105cc426c");
            }
// label_105cc3070:
            *v42 = 1;
            v42[1] = 1;
            memcpy(&mut v42[2],SUB168(v8._0_16_,0),v55);
            v40 = a0[0x20];
            v49 = &mut v27[2];
            v32 = v42;
            v86 = v55;
            if __RNvMsB_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_18DiskReconcileScope11visits_path(v40,v49,v85) & 1 != 0 {
              v24 = v83;
              __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree5child(&mut v28,a0[0x13],a1,&mut v32[2],v86);
              v55 = v85;
              v49 = v27;
              if v87 != 2 {
                v40 = a0[0x13];
                v8[8] = v87;
                v8._0_8_ = v28 as u64;
                v8._9_6_ = v88;
                v8[0xf] = v89;
                v65 = CONCAT17(v92,CONCAT61(v91,v90));
                v12[8] = v93;
                v12._0_8_ = v65;
                v12._9_6_ = v94;
                v12[0xf] = v95;
                v112 = SUB167(v8._0_16_,9);
                v111 = v87;
                v25 = v28;
                v117 = SUB163(v12._0_16_,0xd);
                v116 = v94 as u32;
                v115 = v93;
                v114 = ((v65 as u64) >> 8) as [u8; 7];
                v113 = v90;
                v119 = (v96 >> 0x20) as u32;
                v118 = v96 as i32;
                if *((v40 + 0xd8) as *mut i64) != 0 {
                  v52 = v87 as u64 ^ (((v28 as i64 * 0x517cc1b727220a95) as u64) >> 0x3b | v28 as i64 * 0x2f9836e4e44152a0);
                  if v87 != 1 { // branch-flip
                    v52 = (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0) ^ 0x14;
                    v52 = CONCAT17(v90,v112) ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0);
                    v53 = CONCAT17(v93,v114) ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0);
                    v52 = v116 as u64;
                  }
                  else {
                    v53 = CONCAT17(v90,v112) ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0);
                    v52 = CONCAT17(v93,v114);
                  }
                  v52 ^= v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0;
                  v63 = 0;
                  v43 = (v96 & 0xffffffff ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
                  v45 = *((v40 + 0xc0) as *mut i64);
                  v53 = *((v40 + 200) as *mut u64);
                  v44 = (v43 >> 0x39) as u8;
                  v43 &= v53;
                  v65 = *((v45 + v43) as *mut u64);
                  v52 = CONCAT17(-(((v65 as u64) >> 0x38) as u8 == v44),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == v44),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == v44),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == v44),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == v44),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == v44),CONCAT11(-(((v65 as u64) >> 8) as u8 == v44),-(v65 as u8 == v44))))))));
                  loop {
                    v52 &= 0x8080808080808080;
                    if v52 != 0 {
                      if v87 & 1 != 0 { // branch-flip
                        loop {
                          v6 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
                          v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
                          v40 = v45 + (v43 + ((LZCOUNT(v6 >> 0x20 | v6 << 0x20) as u64) >> 3) & v53) * -0x130;
                          if ((v118 == *((v40 + -0x110) as *mut i32) && (v28 == *((v40 + -0x130) as *mut *mut *mut *mut *mut *mut *mut *mut i64))) && ((*((v40 + -0x128) as *mut u8) != b'\0' && (CONCAT17(v93,v114) == *((v40 + -0x11f) as *mut i64) && CONCAT17(v90,v112) == *((v40 + -0x127) as *mut i64))))) {
                            /* kuna: unstructured goto to label_105cc32b0 */ panic!("kuna: unstructured goto to label_105cc32b0");
                          }
                          v52 = v52 - 1 & v52;
                          if !(v52 != 0) {
                            break;
                          }
                        }
                      }
                      else {
                        loop {
                          v6 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
                          v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
                          v40 = v45 + (v43 + ((LZCOUNT(v6 >> 0x20 | v6 << 0x20) as u64) >> 3) & v53) * -0x130;
                          if (((v118 == *((v40 + -0x110) as *mut i32) && (v28 == *((v40 + -0x130) as *mut *mut *mut *mut *mut *mut *mut *mut i64))) && (*((v40 + -0x128) as *mut u8) & 1 == 0)) && ((CONCAT17(v90,v112) == *((v40 + -0x127) as *mut i64) && CONCAT17(v93,v114) == *((v40 + -0x11f) as *mut i64)) && v116 == *((v40 + -0x117) as *mut u32))) {
                            /* kuna: unstructured goto to label_105cc32b0 */ panic!("kuna: unstructured goto to label_105cc32b0");
                          }
                          v52 = v52 - 1 & v52;
                          if !(v52 != 0) {
                            break;
                          }
                        }
                      }
                    }
                    if NEON_umaxv(CONCAT17(-(((v65 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v65 as u64) >> 8) as u8 == 0xff),-(v65 as u8 == 0xff)))))))),1) & 1 != 0 {
                      break;
                    }
                    v63 += 8;
                    v43 = v43 + v63 & v53;
                    v65 = *((v45 + v43) as *mut u64);
                    v52 = CONCAT17(-(((v65 as u64) >> 0x38) as u8 == v44),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == v44),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == v44),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == v44),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == v44),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == v44),CONCAT11(-(((v65 as u64) >> 8) as u8 == v44),-(v65 as u8 == v44))))))));
                  }
                }
              }
              /* kuna: unstructured goto to label_105cc33c4 */ panic!("kuna: unstructured goto to label_105cc33c4");
            }
            __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree5child(&mut v28,a0[0x13],a1,&mut v32[2],v86);
            if v87 != 2 {
              v9[8] = v87;
              v9._0_8_ = v28 as u64;
              v9._9_6_ = v88;
              v9[0xf] = v89;
              v65 = CONCAT17(v92,CONCAT61(v91,v90));
              v13[8] = v93;
              v13._0_8_ = v65;
              v13._9_6_ = v94;
              v13[0xf] = v95;
              v112 = SUB167(v9._0_16_,9);
              v111 = v87;
              v25 = v28;
              v117 = SUB163(v13._0_16_,0xd);
              v116 = v94 as u32;
              v115 = v93;
              v114 = ((v65 as u64) >> 8) as [u8; 7];
              v113 = v90;
              v119 = (v96 >> 0x20) as u32;
              v118 = v96 as i32;
              __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut a0[0x18],&mut v25);
            }
            /* kuna: unstructured goto to label_105cc36e4 */ panic!("kuna: unstructured goto to label_105cc36e4");
          }
          v42 = v61;
          if v61 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105cc3070 */ panic!("kuna: unstructured goto to label_105cc3070");
          }
// label_105cc426c:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v61,v40);
          (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))();
          return;
        }
        /* kuna: unstructured goto to label_105cc4108 */ panic!("kuna: unstructured goto to label_105cc4108");
      }
      v63 = *((a4 as i64 + 8) as *mut i64);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v56 = 8;
      v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v62,8);
      if v40 != 0 {
        if v60 != core::ptr::null_mut__ {
          v45 = 0;
          v49 = v60;
          loop {
            if v62 - v45 == 0 {
              /* kuna: unstructured goto to label_105cc2eac */ panic!("kuna: unstructured goto to label_105cc2eac");
            }
            v50 = *((v63 + v45) as *mut *mut i64);
            v35 = *v50;
            *v50 = v35 + 1;
            if v35 < 0 {
              (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))();
              return;
            }
            *((v40 + v45) as *mut *mut i64) = v50;
            v45 += 8;
            v49 = (v49 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
            if !(v49 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        /* kuna: unstructured goto to label_105cc2eac */ panic!("kuna: unstructured goto to label_105cc2eac");
      }
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v56,v62);
    v59 = v61;
  }
  else {
    v57 = (v111 as u64 & 3) as *mut *mut *mut *mut *mut *mut *mut i64;
    if v57 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
      if v111 & 3 == 0 {
        if *(&mut v59[2] as *mut u8) == b'\0' {
          /* kuna: unstructured goto to label_105cc2e44 */ panic!("kuna: unstructured goto to label_105cc2e44");
        }
        /* kuna: unstructured goto to label_105cc41f8 */ panic!("kuna: unstructured goto to label_105cc41f8");
      }
      if *((v59 as i64 + 0x1f) as *mut u8) != b'\0' {
        /* kuna: unstructured goto to label_105cc41f8 */ panic!("kuna: unstructured goto to label_105cc41f8");
      }
      /* kuna: unstructured goto to label_105cc2e44 */ panic!("kuna: unstructured goto to label_105cc2e44");
    }
  }
  if v57 != 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
    v62 = (v59 as u64) >> 0x20;
  }
  else {
    v62 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))((v59 as u64) >> 0x20);
  }
  if v62 & 0xff != 0 {
// label_105cc41f8:
    v8._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath8into_arc(a2,a3);
    v37 = a0[0xe];
    if v37 == a0[0xc] {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&mut a0[0xc]);
    }
    v48 = (a0[0xd] + v37 * 0x18) as *mut u64;
    *v48 = SUB168(v8._0_16_,0);
    v48[1] = SUB168(v8._0_16_,8);
    v48[2] = v59 as u64;
    a0[0xe] = v37 + 1;
    return;
  }
// label_105cc2e44:
  if !(2 <= ((v57 as i64 - 2) as u64) && v57 != core::ptr::null_mut__) {
    return;
  }
  v26 = v59 as i64 + -1;
  v33 = 3;
  __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v26);
  return;
// label_105cc32b0:
  if *((v40 + -0x108) as *mut i64) != 1 { // branch-flip
    if v33 & 1 == 0 {
// label_105cc32d0:
      v65 = CONCAT17(v95,CONCAT61(v94,v93));
      v102 = ((v65 as u64) >> 8) as [u8; 7];
      v103 = v96;
      v98 = CONCAT16(v89,v88);
      v100 = CONCAT16(v92,v91);
      v99 = v90;
      v101 = v93;
      v29 = v28;
      v97 = v87;
      v111 = v87;
      v25 = v28;
      v117 = ((v65 as u64) >> 0x28) as [u8; 3];
      v115 = v93;
      v113 = v90;
      v112 = v98;
      v114 = v100;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut a0[0x18],&mut v25);
      v40 = a0[0x13];
      if *((v40 + 0xd8) as *mut i64) != 0 {
        v53 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdEB1T_(v40 + 0xe0,&mut v29);
        v63 = 0;
        v45 = *((v40 + 0xc0) as *mut i64);
        v52 = *((v40 + 200) as *mut u64);
        v44 = (v53 >> 0x39) as u8;
        v53 &= v52;
        v65 = *((v45 + v53) as *mut u64);
        v55 = CONCAT17(-(((v65 as u64) >> 0x38) as u8 == v44),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == v44),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == v44),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == v44),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == v44),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == v44),CONCAT11(-(((v65 as u64) >> 8) as u8 == v44),-(v65 as u8 == v44)))))))) & 0x8080808080808080;
        loop {
          if v55 == 0 {
            if NEON_umaxv(CONCAT17(-(((v65 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v65 as u64) >> 8) as u8 == 0xff),-(v65 as u8 == 0xff)))))))),1) & 1 == 0 {
              v63 += 8;
              v53 = v53 + v63 & v52;
              v65 = *((v45 + v53) as *mut u64);
              v55 = CONCAT17(-(((v65 as u64) >> 0x38) as u8 == v44),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == v44),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == v44),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == v44),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == v44),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == v44),CONCAT11(-(((v65 as u64) >> 8) as u8 == v44),-(v65 as u8 == v44)))))))) & 0x8080808080808080;
              continue;
            }
            /* kuna: unstructured goto to label_105cc36e4 */ panic!("kuna: unstructured goto to label_105cc36e4");
          }
          v43 = (v55 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v55 >> 7 & 0xff00ff00ff00ff) << 8;
          v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
          v35 = v45 + (v53 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v52) * -0x130;
          if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtB2_10EquivalentBq_E10equivalentBu_(&mut v29,v35 + -0x130) & 1 != 0 {
            v55 = v85;
            v49 = v27;
            if *((v35 + -0xe7) as *mut u8) != v24 { // branch-flip
              __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree13entry_path_of(&mut v28,v40,&mut v29);
              if v28 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                v40 = a0[2];
                if v40 == *a0 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint33HistoryCheckpointScratchBufferRefE8grow_oneBQ_(a0);
                }
                v48 = (a0[1] + v40 * 0xe0) as *mut u64;
                *v48 = 5;
                v48[1] = v28 as u64;
                v48[2] = CONCAT17(v89,CONCAT61(v88,v87));
                v48[3] = CONCAT17(v92,CONCAT61(v91,v90));
                v14[8] = v97;
                v14._0_8_ = v29 as u64;
                v14._9_7_ = v98;
                *(&mut v48[4] as *mut [u8; 16]) = v14._0_16_;
                v48[6] = CONCAT71(v100,v99);
                v48[7] = CONCAT71(v102,v101);
                v48[8] = v103;
                a0[2] = v40 + 1;
              }
              v36 = *v27;
              *v27 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
              if (v36 as i64) < 0 {
                (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))();
                return;
              }
              v120 = v27;
              v121 = v85;
              v25 = CONCAT71(v79,v33) as *mut *mut *mut *mut *mut *mut *mut i64;
              v112 = ((v26 as u64) >> 8) as [u8; 7];
              v111 = v26 as u8;
              v117 = ((v81 as u64) >> 0x28) as [u8; 3];
              v116 = ((v81 as u64) >> 8) as u32;
              v115 = v81 as u8;
              v114 = ((v80 as u64) >> 8) as [u8; 7];
              v113 = v80 as u8;
              v119 = ((v84 as [u8; 6]) >> 0x10) as u32;
              v118 = CONCAT62(v84,CONCAT11(v83,v82)) as i32;
              __RNvMsC_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8DiskScan17capture_new_entry(a0,&mut v25,v20);
            }
            else {
              v5 = *((v35 + -8) as *mut u8);
              if v5 != b'\0' { // branch-flip
                if __RNvMsC_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8DiskScan18needs_content_read(a0,&mut v29,&mut v33) & 1 != 0 {
                  v55 = v85;
                  v49 = v27;
                  if v24 != 0x2 { // branch-flip
                    v36 = *v27;
                    *v27 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
                    if (v36 as i64) < 0 {
                      (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))();
                      return;
                    }
                    v25 = CONCAT71(v79,v33) as *mut *mut *mut *mut *mut *mut *mut i64;
                    v112 = ((v26 as u64) >> 8) as [u8; 7];
                    v111 = v26 as u8;
                    v114 = ((v80 as u64) >> 8) as [u8; 7];
                    v113 = v80 as u8;
                    v117 = ((v81 as u64) >> 0x28) as [u8; 3];
                    v116 = ((v81 as u64) >> 8) as u32;
                    v115 = v81 as u8;
                    v15[8] = v97;
                    v15._0_8_ = v29 as u64;
                    v15._9_7_ = v98;
                    v18._1_7_ = v100;
                    v18[0] = v99;
                    v18[8] = v101;
                    v18._9_7_ = v102;
                    v121 = SUB168(v15._0_16_,8);
                    v120 = v29;
                    v119 = ((v84 as [u8; 6]) >> 0x10) as u32;
                    v118 = CONCAT62(v84,CONCAT11(v83,v82)) as i32;
                    v122 = v103;
                    v40 = a0[5];
                    if v40 == a0[3] {
                      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut a0[3]);
                    }
                    v46 = (a0[4] + v40 * 0x60) as *mut [u8; 16];
                    *(v46[1] as *mut u64) = CONCAT71(v114,v113);
                    *(&mut v46[1][8] as *mut u64) = CONCAT35(v117,CONCAT41(v116,v115));
                    *(v46[2] as *mut u64) = CONCAT44(v119,v118);
                    *(&mut v46[2][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v120;
                    *(v46[3] as *mut u64) = v121;
                    *(&mut v46[3][8] as *mut u64) = v18._0_8_;
                    *(v46[4] as *mut u64) = v18._8_8_;
                    *(&mut v46[4][8] as *mut u64) = v122;
                    v19[8] = v111;
                    v19._0_8_ = v25 as u64;
                    v19._9_7_ = v112;
                    *v46 = v19._0_16_;
                    *(v46[5] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v49;
                    *(&mut v46[5][8] as *mut u64) = v55;
                    a0[5] = v40 + 1;
                  }
                  else {
                    (**((a0[0x10] + 0x60) as *mut *mut *const ()))(&mut v25,a0[0xf],&mut v27[2],v85);
                    v1 = v25;
                    if v25 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                      v28 = CONCAT71(v112,v111) as *mut *mut *mut *mut *mut *mut *mut i64;
                      v89 = ((v114 as [u8; 7]) >> 0x30) as u8;
                      v88 = v114 as [u8; 6];
                      v87 = v113;
                      v36 = *v49;
                      *v49 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
                      if (v36 as i64) < 0 {
                        (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))();
                        return;
                      }
                      v17[8] = v101;
                      v17._0_8_ = CONCAT71(v100,v99);
                      v17._9_7_ = v102;
                      v117 = ((v98 as [u8; 7]) >> 0x20) as [u8; 3];
                      v116 = v98 as u32;
                      v115 = v97;
                      v114 = ((v29 as u64) >> 8) as [u8; 7];
                      v113 = v29 as u8;
                      v120 = SUB168(v17._0_16_,8);
                      v119 = ((v100 as [u8; 7]) >> 0x18) as u32;
                      v118 = CONCAT71(v100,v99) as i32;
                      v121 = v103;
                      v40 = a0[2];
                      if v40 == *a0 {
                        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint33HistoryCheckpointScratchBufferRefE8grow_oneBQ_(a0);
                      }
                      v48 = (a0[1] + v40 * 0xe0) as *mut u64;
                      *v48 = 7;
                      v48[3] = v80;
                      v48[4] = v81;
                      v48[1] = CONCAT71(v79,v33);
                      v48[2] = v26;
                      v48[5] = CONCAT62(v84,CONCAT11(v83,v82));
                      v48[6] = 2;
                      v48[7] = v1 as u64;
                      v48[8] = v28 as u64;
                      v48[9] = CONCAT17(v89,CONCAT61(v88,v87));
                      v48[10] = v25 as u64;
                      v48[0xb] = CONCAT71(v112,v111);
                      v48[0xc] = CONCAT71(v114,v113);
                      v48[0xd] = CONCAT35(v117,CONCAT41(v116,v115));
                      v22._4_4_ = v119;
                      v22._0_4_ = v118;
                      v22._8_8_ = v120 as u64;
                      *(&mut v48[0xe] as *mut [u8; 16]) = v22._0_16_;
                      v48[0x10] = v121;
                      v48[0x11] = v49 as u64;
                      v48[0x12] = v55;
                      a0[2] = v40 + 1;
                    }
                    else {
                      v65 = CONCAT71(v112,v111);
                      v36 = *v49;
                      *v49 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
                      if (v36 as i64) < 0 {
                        (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))();
                        return;
                      }
                      v40 = a0[0xe];
                      if v40 == a0[0xc] {
                        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&mut a0[0xc]);
                      }
                      v48 = (a0[0xd] + v40 * 0x18) as *mut u64;
                      *v48 = v49 as u64;
                      v48[1] = v55;
                      v48[2] = v65;
                      a0[0xe] = v40 + 1;
                    }
                  }
                }
                if (v5 == 0x1 && (v40 = a0[0xf], v47 = *((a0[0x10] + 0x70) as *mut *mut *const ()), (*v47)(v40) & 1 == 0)) {
                  v40 = a0[0x13];
                  v44 = 0;
                  if *((v40 + 0xd8) as *mut i64) == 0 {
                    /* kuna: unstructured goto to label_105cc4060 */ panic!("kuna: unstructured goto to label_105cc4060");
                  }
                  v53 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdEB1T_(v40 + 0xe0,&mut v29);
                  v63 = 0;
                  v45 = *((v40 + 0xc0) as *mut i64);
                  v52 = *((v40 + 200) as *mut u64);
                  v44 = (v53 >> 0x39) as u8;
                  v53 &= v52;
                  v65 = *((v45 + v53) as *mut u64);
                  v55 = CONCAT17(-(((v65 as u64) >> 0x38) as u8 == v44),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == v44),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == v44),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == v44),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == v44),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == v44),CONCAT11(-(((v65 as u64) >> 8) as u8 == v44),-(v65 as u8 == v44)))))))) & 0x8080808080808080;
                  /* kuna: unstructured goto to label_105cc3fe0 */ panic!("kuna: unstructured goto to label_105cc3fe0");
                }
              }
              else {
                v40 = a0[0x20];
                v1 = &mut v27[2];
                if __RNvMsB_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_18DiskReconcileScope11visits_path(v40,v1,v85) & 1 != 0 {
                  __RNvMsC_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8DiskScan11refresh_dir(a0,&mut v29,&mut v49[2],v55,v20);
                }
              }
            }
            /* kuna: unstructured goto to label_105cc36e4 */ panic!("kuna: unstructured goto to label_105cc36e4");
          }
          v55 = v55 - 1 & v55;
        }
      }
      /* kuna: unstructured goto to label_105cc36e4 */ panic!("kuna: unstructured goto to label_105cc36e4");
    }
  }
  else if (v33 & 1 != 0 && (*((v40 + -0x100) as *mut i64) == v26)) {
    /* kuna: unstructured goto to label_105cc32d0 */ panic!("kuna: unstructured goto to label_105cc32d0");
  }
// label_105cc33c4:
  v65 = v20._8_8_;
  v63 = (v74 as i64) << 3;
  v40 = v63;
  loop {
    if v40 == 0 {
      /* kuna: unstructured goto to label_105cc3430 */ panic!("kuna: unstructured goto to label_105cc3430");
    }
    v45 = __RINvMs_NtCs8EAXO0pmA5V_6ignore9gitignoreNtB5_9Gitignore27matched_path_or_any_parentsRNtNtCs82bWklYMk3w_3std4path4PathECs3D23YHuNlAj_7deltadb(*((v65 + v40 + -8) as *mut i64) + 0x10,&mut v49[2],v55,v24 == b'\0');
    v40 -= 8;
    if !(v45 == 0) {
      break;
    }
  }
  if v45 != 1 { // branch-flip
// label_105cc3430:
    v58 = 0;
    v38 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyB1m_ECs3D23YHuNlAj_7deltadb(a0[0x12],&mut v27[2],v85);
  }
  else {
    v58 = 1;
    v38 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyB1m_ECs3D23YHuNlAj_7deltadb(a0[0x12],&mut v27[2],v85);
  }
  if v38 != 0 {
    v61 = a0[0x11] as *mut i64;
    if *v61 != 0 {
      v39 = __RNvNtCs3D23YHuNlAj_7deltadb8worktree16linked_path_kind(a0[0xf],*((a0[0x10] + 0x90) as *mut u64),*v61 + (*((v61[1] + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,*((v61[1] + 0x90) as *mut u64),&mut v27[2],v85);
      v55 = v85;
      v49 = v27;
      loop {
        if v63 == 0 {
          /* kuna: unstructured goto to label_105cc3500 */ panic!("kuna: unstructured goto to label_105cc3500");
        }
        v40 = __RINvMs_NtCs8EAXO0pmA5V_6ignore9gitignoreNtB5_9Gitignore27matched_path_or_any_parentsRNtNtCs82bWklYMk3w_3std4path4PathECs3D23YHuNlAj_7deltadb(*((v65 + -8 + v63) as *mut i64) + 0x10,&mut v49[2],v55,v39 & 0xff == 0);
        v63 -= 8;
        if !(v40 == 0) {
          break;
        }
      }
      if v40 == 1 {
        __RNvNtCs3D23YHuNlAj_7deltadb8worktree21reconcile_linked_file(a0[0xf],a0[0x10],*v61 + (*((v61[1] + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v61[1],&mut v27[2],v85,*(a0[0x21] as *mut u64));
        /* kuna: unstructured goto to label_105cc36e4 */ panic!("kuna: unstructured goto to label_105cc36e4");
      }
// label_105cc3500:
      if 2 <= dat_109a3e0f8 {
        v40 = a0[0x12] + 0x20;
        v89 = 0;
        v88 = 0x106075c;
        v87 = 0xc;
        v92 = ((v40 as u64) >> 0x38) as u8;
        v91 = ((v40 as u64) >> 8) as [u8; 6];
        v90 = v40 as u8;
        v95 = 0;
        v94 = 0x1062ff8;
        v93 = 0x4c;
        v30[0] = 0;
        v124 = &mut v28 as *mut *mut *mut *mut *mut *mut *mut i64;
        v123 = 0x109434e88;
        v25 = core::ptr::null_mut__;
        v112 = 0x1091d5c;
        v111 = 0x90;
        v117 = ((v3 as u64) >> 0x28) as [u8; 3];
        v116 = ((v3 as u64) >> 8) as u32;
        v115 = v3 as u8;
        v114 = ((v56 as u64) >> 8) as [u8; 7];
        v113 = v56 as u8;
        v18._8_8_ = 0x11;
        v18._0_8_ = 0x1091d5c90;
        v119 = 1;
        v118 = 0x9434b80;
        v121 = v62;
        v120 = v60;
        v122 = v23;
        v125 = v30;
        v126 = 0x10994cbb0;
        v28 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut i64;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v31,&mut v25);
      }
    }
  }
  if v58 {
// label_105cc36e4:
    v40 = *v32;
    *v32 = v40 + -1;
    LORelease();
    if v40 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v32);
    }
// label_105cc3714:
    v36 = *v27;
    *v27 = (v36 as i64 + -1) as *mut *mut *mut *mut *mut *mut i64;
    LORelease();
    if v36 == 0x1 as *mut *mut *mut *mut *mut *mut i64 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v27);
    }
    /* kuna: unstructured goto to label_105cc2fd4 */ panic!("kuna: unstructured goto to label_105cc2fd4");
  }
  if (CONCAT71(v79,v33) == 1 && (v40 = a0[0x13], *((v40 + 0x118) as *mut i64) != 0)) {
    v63 = 0;
    v45 = *((v40 + 0x100) as *mut i64);
    v52 = *((v40 + 0x108) as *mut u64);
    v54 = (((v26 * 0x517cc1b727220a95) as u64) >> 0x39) as u8;
    v53 = v26 * 0x517cc1b727220a95 & v52;
    v7 = (v45 + v53) as *mut u8;
    v44 = *v7;
    v51 = v7[1];
    v66 = v7[2];
    v67 = v7[3];
    v68 = v7[4];
    v69 = v7[5];
    v70 = v7[6];
    v71 = v7[7];
    v55 = CONCAT17(-(v71 == v54),CONCAT16(-(v70 == v54),CONCAT15(-(v69 == v54),CONCAT14(-(v68 == v54),CONCAT13(-(v67 == v54),CONCAT12(-(v66 == v54),CONCAT11(-(v51 == v54),-(v44 == v54)))))))) & 0x8080808080808080;
    loop {
      if v55 == 0 {
        if NEON_umaxv(CONCAT17(-(v71 == 0xff),CONCAT16(-(v70 == 0xff),CONCAT15(-(v69 == 0xff),CONCAT14(-(v68 == 0xff),CONCAT13(-(v67 == 0xff),CONCAT12(-(v66 == 0xff),CONCAT11(-(v51 == 0xff),-(v44 == 0xff)))))))),1) & 1 == 0 {
          v63 += 8;
          v53 = v53 + v63 & v52;
          v7 = (v45 + v53) as *mut u8;
          v44 = *v7;
          v51 = v7[1];
          v66 = v7[2];
          v67 = v7[3];
          v68 = v7[4];
          v69 = v7[5];
          v70 = v7[6];
          v71 = v7[7];
          v55 = CONCAT17(-(v71 == v54),CONCAT16(-(v70 == v54),CONCAT15(-(v69 == v54),CONCAT14(-(v68 == v54),CONCAT13(-(v67 == v54),CONCAT12(-(v66 == v54),CONCAT11(-(v51 == v54),-(v44 == v54)))))))) & 0x8080808080808080;
          continue;
        }
        /* kuna: unstructured goto to label_105cc3938 */ panic!("kuna: unstructured goto to label_105cc3938");
      }
      v43 = (v55 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v55 >> 7 & 0xff00ff00ff00ff) << 8;
      v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
      v35 = v45 + (v53 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v52) * -0x30;
      if v26 == *((v35 + -0x30) as *mut i64) {
        v49 = *((v35 + -0x28) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
        v44 = *((v35 + -0x20) as *mut u8);
        v28 = *((v35 + -0x1f) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
        v64 = *((v35 + -0x17) as *mut u64);
        v88 = ((v64 as u64) >> 8) as [u8; 6];
        v87 = v64 as u8;
        v65 = *((v35 + -0x10) as *mut u64);
        v55 = *((v35 + -8) as *mut u64);
        v91 = ((v65 as u64) >> 0x10) as [u8; 6];
        v90 = ((v65 as u64) >> 8) as u8;
        v89 = v65 as u8;
        v94 = (v55 >> 0x10) as [u8; 6];
        v93 = (v55 >> 8) as u8;
        v92 = v55 as u8;
        if v44 != 2 {
          v114 = v64 as [u8; 7];
          v113 = ((v28 as u64) >> 0x38) as u8;
          v112 = SUB87(v28,0);
          v117 = ((v65 as u64) >> 0x28) as [u8; 3];
          v116 = ((v65 as u64) >> 8) as u32;
          v119 = (v55 >> 0x20) as u32;
          v118 = v55 as i32;
          if *((v40 + 0xd8) as *mut i64) != 0 {
            v52 = v44 as u64 ^ (((v49 as i64 * 0x517cc1b727220a95) as u64) >> 0x3b | v49 as i64 * 0x2f9836e4e44152a0);
            if v44 & 1 != 0 { // branch-flip
              v53 = v28 as u64 ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0);
              v52 = CONCAT17(v89,v114);
            }
            else {
              v52 = (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0) ^ 0x14;
              v52 = v28 as u64 ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0);
              v53 = CONCAT17(v89,v114) ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0);
              v52 = v116 as u64;
            }
            v52 ^= v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0;
            v63 = 0;
            v53 = (v55 & 0xffffffff ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
            v45 = *((v40 + 0xc0) as *mut i64);
            v52 = *((v40 + 200) as *mut u64);
            v51 = (v53 >> 0x39) as u8;
            v53 &= v52;
            v65 = *((v45 + v53) as *mut u64);
            v55 = CONCAT17(-(((v65 as u64) >> 0x38) as u8 == v51),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == v51),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == v51),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == v51),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == v51),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == v51),CONCAT11(-(((v65 as u64) >> 8) as u8 == v51),-(v65 as u8 == v51))))))));
            loop {
              v55 &= 0x8080808080808080;
              if v55 != 0 {
                if v44 & 1 != 0 { // branch-flip
                  loop {
                    v43 = (v55 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v55 >> 7 & 0xff00ff00ff00ff) << 8;
                    v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
                    v43 = v53 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v52;
                    v40 = v45 + v43 * -0x130;
                    if ((v118 == *((v40 + -0x110) as *mut i32) && (v49 == *((v40 + -0x130) as *mut *mut *mut *mut *mut *mut *mut *mut i64))) && ((*((v40 + -0x128) as *mut u8) != b'\0' && (CONCAT17(v89,v114) == *((v40 + -0x11f) as *mut i64) && v28 == *((v40 + -0x127) as *mut *mut *mut *mut *mut *mut *mut *mut i64))))) {
                      /* kuna: unstructured goto to label_105cc3910 */ panic!("kuna: unstructured goto to label_105cc3910");
                    }
                    v55 = v55 - 1 & v55;
                    if !(v55 != 0) {
                      break;
                    }
                  }
                }
                else {
                  loop {
                    v43 = (v55 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v55 >> 7 & 0xff00ff00ff00ff) << 8;
                    v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
                    v43 = v53 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v52;
                    v40 = v45 + v43 * -0x130;
                    if (((v118 == *((v40 + -0x110) as *mut i32) && (v49 == *((v40 + -0x130) as *mut *mut *mut *mut *mut *mut *mut *mut i64))) && (*((v40 + -0x128) as *mut u8) & 1 == 0)) && ((v28 == *((v40 + -0x127) as *mut *mut *mut *mut *mut *mut *mut *mut i64) && CONCAT17(v89,v114) == *((v40 + -0x11f) as *mut i64)) && v116 == *((v40 + -0x117) as *mut u32))) {
                      /* kuna: unstructured goto to label_105cc3910 */ panic!("kuna: unstructured goto to label_105cc3910");
                    }
                    v55 = v55 - 1 & v55;
                    if !(v55 != 0) {
                      break;
                    }
                  }
                }
              }
              if NEON_umaxv(CONCAT17(-(((v65 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v65 as u64) >> 8) as u8 == 0xff),-(v65 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v63 += 8;
              v53 = v53 + v63 & v52;
              v65 = *((v45 + v53) as *mut u64);
              v55 = CONCAT17(-(((v65 as u64) >> 0x38) as u8 == v51),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == v51),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == v51),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == v51),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == v51),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == v51),CONCAT11(-(((v65 as u64) >> 8) as u8 == v51),-(v65 as u8 == v51))))))));
            }
          }
        }
        /* kuna: unstructured goto to label_105cc3938 */ panic!("kuna: unstructured goto to label_105cc3938");
      }
      v55 = v55 - 1 & v55;
    }
  }
  /* kuna: unstructured goto to label_105cc3938 */ panic!("kuna: unstructured goto to label_105cc3938");
// label_105cc3fe0:
  if v55 == 0 {
    if NEON_umaxv(CONCAT17(-(((v65 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v65 as u64) >> 8) as u8 == 0xff),-(v65 as u8 == 0xff)))))))),1) & 1 == 0 {
      v63 += 8;
      v53 = v53 + v63 & v52;
      v65 = *((v45 + v53) as *mut u64);
      v55 = CONCAT17(-(((v65 as u64) >> 0x38) as u8 == v44),CONCAT16(-(((v65 as u64) >> 0x30) as u8 == v44),CONCAT15(-(((v65 as u64) >> 0x28) as u8 == v44),CONCAT14(-(((v65 as u64) >> 0x20) as u8 == v44),CONCAT13(-(((v65 as u64) >> 0x18) as u8 == v44),CONCAT12(-(((v65 as u64) >> 0x10) as u8 == v44),CONCAT11(-(((v65 as u64) >> 8) as u8 == v44),-(v65 as u8 == v44)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_105cc3fe0 */ panic!("kuna: unstructured goto to label_105cc3fe0");
    }
    v44 = 0;
// label_105cc4060:
    v55 = v85;
    v49 = v27;
    v51 = v82;
    if v82 != v44 & 1 {
      v36 = *v27;
      *v27 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
      if (v36 as i64) < 0 {
        (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))();
        return;
      }
      v40 = a0[2];
      if v40 == *a0 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint33HistoryCheckpointScratchBufferRefE8grow_oneBQ_(a0);
      }
      v48 = (a0[1] + v40 * 0xe0) as *mut u64;
      *v48 = 8;
      v48[5] = CONCAT62(v84,CONCAT11(v83,v82));
      v48[3] = v80;
      v48[4] = v81;
      v48[1] = CONCAT71(v79,v33);
      v48[2] = v26;
      v16[8] = v97;
      v16._0_8_ = v29 as u64;
      v16._9_7_ = v98;
      *(&mut v48[6] as *mut [u8; 16]) = v16._0_16_;
      v48[8] = CONCAT71(v100,v99);
      v48[9] = CONCAT71(v102,v101);
      v48[10] = v103;
      v48[0xb] = v49 as u64;
      v48[0xc] = v55;
      *(&mut v48[0xd] as *mut u8) = v51;
      a0[2] = v40 + 1;
    }
    /* kuna: unstructured goto to label_105cc36e4 */ panic!("kuna: unstructured goto to label_105cc36e4");
  }
  v43 = (v55 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v55 >> 7 & 0xff00ff00ff00ff) << 8;
  v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
  v40 = v45 + (v53 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v52) * -0x130;
  if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtB2_10EquivalentBq_E10equivalentBu_(&mut v29,v40 + -0x130) & 1 != 0 {
    v44 = *((v40 + -0x70) as *mut u8);
    /* kuna: unstructured goto to label_105cc4060 */ panic!("kuna: unstructured goto to label_105cc4060");
  }
  v55 = v55 - 1 & v55;
  /* kuna: unstructured goto to label_105cc3fe0 */ panic!("kuna: unstructured goto to label_105cc3fe0");
// label_105cc3910:
  if *((v45 + v43 * -0x130 + -0xe7) as *mut u8) == v24 {
    v25 = v49;
    v111 = v44;
    v115 = v89;
    if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&mut a0[0x18],&mut v25) == 0 {
      v107 = CONCAT61(v88,v87);
      v106 = ((v28 as u64) >> 0x38) as u8;
      v105 = SUB87(v28,0);
      v65 = CONCAT62(v91,CONCAT11(v90,v89));
      v11[8] = v92;
      v11._0_8_ = v65;
      v11[9] = v93;
      v11._10_6_ = v94;
      v110 = SUB168(v11._0_16_,8);
      v109 = ((v65 as u64) >> 8) as [u8; 7];
      v108 = v89;
      v34 = v49;
      v104 = v44;
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree13entry_path_of(&mut v25,a0[0x13],&mut v34);
      if v25 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_rename_source_pathfailed_to_replay_disk_delta_onto_mount_chaindisk_edited_file_did_not_resolve_on_the_mount_delta_chaindisk_edited_file_had_no_content_version_on_the_mount_delta_chainpermit_channel_has_capacity_for_every_initial_permitinternal_error__entered_unreachable_code__file_content_cannot_be_a_symlinkits_history_was_reset_before_a_frontier_was_recordedthe_worktree_advanced_during_directory_adoptionmount_does_not_belong_to_this_worktreeworktree_mount_is_no_longer_runningworktree_tree_should_have_a_root_directorynode_presentwinning_basename_came_from_a_valid_pathinternal_error__entered_unreachable_code__Equal_Delete_should_match_up_created_leaf_should_have_a_file_versioncreated_leaf_should_have_a_logical_pathguarded_above_,0x12,0x109937ee8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v89 = ((v112 as [u8; 7]) >> 0x30) as u8;
      v88 = v112 as [u8; 6];
      v87 = v111;
      v28 = v25;
      v92 = ((v114 as [u8; 7]) >> 0x30) as u8;
      v91 = v114 as [u8; 6];
      v90 = v113;
      if v24 != b'\0' { // branch-flip
        v39 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8DiskScan18needs_content_read(a0,&mut v34,&mut v33);
        v40 = -1;
        if v24 == 0x2 {
          v55 = v85;
          v49 = v27;
          if v39 != 0 {
            (**((a0[0x10] + 0x60) as *mut *mut *const ()))(&mut v25,a0[0xf],&mut v27[2],v85);
            if v25 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
              v21._1_7_ = v112;
              v21[0] = v111;
              v21[8] = v113;
              v21._9_7_ = v114;
              v40 = 2;
              v73 = v25;
            }
            else {
              v65 = CONCAT71(v112,v111);
              v36 = *v49;
              *v49 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
              if (v36 as i64) < 0 {
                (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))();
                return;
              }
              v40 = a0[0xe];
              if v40 == a0[0xc] {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&mut a0[0xc]);
              }
              v48 = (a0[0xd] + v40 * 0x18) as *mut u64;
              *v48 = v49 as u64;
              v48[1] = v55;
              v48[2] = v65;
              a0[0xe] = v40 + 1;
              v40 = -1;
            }
            v39 = 1;
          }
        }
      }
      else {
        v39 = 0;
        v40 = -1;
      }
      v8._0_16_ = v18._0_16_;
      v52 = v86;
      v61 = v32;
      v55 = v85;
      v49 = v27;
      v45 = a0[2];
      v63 = *v32;
      *v32 = v63 + 1;
      if (v63 < 0 || (v36 = *v27, *v27 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64, (v36 as i64) < 0)) {
        (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))();
        return;
      }
      v25 = CONCAT71(v79,v33) as *mut *mut *mut *mut *mut *mut *mut i64;
      v112 = ((v26 as u64) >> 8) as [u8; 7];
      v111 = v26 as u8;
      v117 = ((v81 as u64) >> 0x28) as [u8; 3];
      v116 = ((v81 as u64) >> 8) as u32;
      v115 = v81 as u8;
      v114 = ((v80 as u64) >> 8) as [u8; 7];
      v113 = v80 as u8;
      v119 = ((v84 as [u8; 6]) >> 0x10) as u32;
      v118 = CONCAT62(v84,CONCAT11(v83,v82)) as i32;
      v10[8] = v87;
      v10._0_8_ = v28 as u64;
      v10._9_6_ = v88;
      v10[0xf] = v89;
      v121 = SUB168(v10._0_16_,8);
      v120 = v28;
      v18._1_6_ = v91;
      v18[0] = v90;
      v18[7] = v92;
      v18._8_8_ = SUB168(v8._0_16_,8);
      v63 = a0[2];
      if v63 == *a0 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint33HistoryCheckpointScratchBufferRefE8grow_oneBQ_(a0);
      }
      v53 = v85;
      v1 = v27;
      v42 = (a0[1] + v63 * 0xe0) as *mut i64;
      *v42 = v25 as i64;
      v42[1] = CONCAT71(v112,v111);
      v42[2] = CONCAT71(v114,v113);
      v42[3] = CONCAT35(v117,CONCAT41(v116,v115));
      v42[4] = CONCAT44(v119,v118);
      v42[5] = v120 as i64;
      v42[6] = v121;
      v42[7] = v18._0_8_;
      v42[10] = v21._0_8_;
      v42[0xb] = v21._8_8_;
      v42[0xe] = v34 as i64;
      v42[0xf] = CONCAT71(v105,v104);
      v42[0x10] = CONCAT71(v107,v106);
      v42[0x11] = CONCAT71(v109,v108);
      v35 = *(a1[1] as *mut i64);
      v72 = *(&mut a1[1][8] as *mut i64);
      *(&mut v42[0x13] as *mut [u8; 16]) = *a1;
      v42[8] = v40;
      v42[9] = v73 as i64;
      v42[0x12] = v110;
      v42[0x15] = v35;
      v42[0x16] = v72;
      v42[0x17] = *(a1[2] as *mut i64);
      v42[0x18] = v61 as i64;
      v42[0x19] = v52;
      v42[0x1a] = v49 as i64;
      v42[0x1b] = v55;
      a0[2] = v63 + 1;
      v2 = 0;
      if v24 == 0x1 {
        v2 = v39;
      }
      if v2 & 1 != 0 { // branch-flip
        v36 = *v27;
        *v27 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
        if (v36 as i64) < 0 {
          (*(SoftwareBreakpoint(1,0x105cc427c) as *mut *const ()))();
          return;
        }
        v25 = CONCAT71(v79,v33) as *mut *mut *mut *mut *mut *mut i64;
        v112 = ((v26 as u64) >> 8) as [u8; 7];
        v111 = v26 as u8;
        v117 = ((v81 as u64) >> 0x28) as [u8; 3];
        v116 = ((v81 as u64) >> 8) as u32;
        v115 = v81 as u8;
        v114 = ((v80 as u64) >> 8) as [u8; 7];
        v113 = v80 as u8;
        v119 = ((v84 as [u8; 6]) >> 0x10) as u32;
        v118 = CONCAT62(v84,CONCAT11(v83,v82)) as i32;
        v40 = a0[5];
        if v40 == a0[3] {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut a0[3]);
        }
        v48 = (a0[4] + v40 * 0x60) as *mut u64;
        *v48 = v25 as u64;
        v48[1] = CONCAT71(v112,v111);
        v48[2] = CONCAT71(v114,v113);
        v48[3] = CONCAT35(v117,CONCAT41(v116,v115));
        v48[4] = CONCAT44(v119,v118);
        v48[5] = v45;
        *(&mut v48[6] as *mut u8) = 4;
        v48[10] = v1 as u64;
        v48[0xb] = v53;
        a0[5] = v40 + 1;
        v112 = v105;
        v111 = v104;
        v25 = v34;
        v117 = ((v109 as [u8; 7]) >> 0x20) as [u8; 3];
        v116 = v109 as u32;
        v115 = v108;
        v114 = v107;
        v113 = v106;
        v119 = ((v110 as u64) >> 0x20) as u32;
        v118 = v110 as i32;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut a0[0x18],&mut v25);
      }
      else {
        v112 = v105;
        v111 = v104;
        v25 = v34;
        v117 = ((v109 as [u8; 7]) >> 0x20) as [u8; 3];
        v116 = v109 as u32;
        v115 = v108;
        v114 = v107;
        v113 = v106;
        v119 = ((v110 as u64) >> 0x20) as u32;
        v118 = v110 as i32;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut a0[0x18],&mut v25);
        if (v24 == b'\0' && (v40 = a0[0x20], v49 = &mut v27[2], __RNvMsB_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_18DiskReconcileScope11visits_path(v40,v49,v85) & 1 != 0)) {
          __RNvMsC_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8DiskScan11refresh_dir(a0,&mut v34,&mut v27[2],v85,v20);
        }
      }
      /* kuna: unstructured goto to label_105cc36e4 */ panic!("kuna: unstructured goto to label_105cc36e4");
    }
  }
// label_105cc3938:
  v25 = CONCAT71(v79,v33) as *mut *mut *mut *mut *mut *mut *mut i64;
  v112 = ((v26 as u64) >> 8) as [u8; 7];
  v111 = v26 as u8;
  v117 = ((v81 as u64) >> 0x28) as [u8; 3];
  v116 = ((v81 as u64) >> 8) as u32;
  v115 = v81 as u8;
  v114 = ((v80 as u64) >> 8) as [u8; 7];
  v113 = v80 as u8;
  v120 = v27;
  v119 = ((v84 as [u8; 6]) >> 0x10) as u32;
  v118 = CONCAT62(v84,CONCAT11(v83,v82)) as i32;
  v121 = v85;
  __RNvMsC_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8DiskScan17capture_new_entry(a0,&mut v25,v20);
  v40 = *v32;
  *v32 = v40 + -1;
  LORelease();
  if v40 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v32);
  }
// label_105cc2fd4:
  if v50 == &mut v59[v37 * 7] {
    /* kuna: unstructured goto to label_105cc4164 */ panic!("kuna: unstructured goto to label_105cc4164");
  }
  /* kuna: unstructured goto to label_105cc2fe0 */ panic!("kuna: unstructured goto to label_105cc2fe0");
}