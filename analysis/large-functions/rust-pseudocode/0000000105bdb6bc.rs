// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105bdb6bc
// Symbol: __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE19converge_visibilityB1q_EB8_
// Demangled: <deltadb::fragment_index::FragmentIndex<deltadb::delta::DeltaId, deltadb::storage::StorageAllocator>>::converge_visibility::<deltadb::storage::StorageAllocator>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE19converge_visibilityB1q_EB8_(mut a0: *mut (), mut a1: i64) -> u64 // return-dupe
{
  let mut v1: u64; // x10 | x12 | x2
  let mut v2: u64; // x12 | x13 | x27
  let mut v3: u8; // tmp
  let mut v4: [u8; 16]; // q0 | stack - 0x130 | stack - 0x3b0 | stack - 0x3d7 | stack - 0x3db | stack - 0x3df | stack - 0x3e0 | stack - 0xc0 | w14 | x10 | x22 | x8 | x9
  let mut v5: [u8; 16]; // d2 | q1 | q2 | stack - 0x133 | stack - 0x137 | stack - 0x138 | stack - 0x13f | stack - 0x140 | stack - 0x1a0
  let mut v6: [u8; 16]; // d0 | q0 | q1 | stack - 0x110 | stack - 0xd7 | stack - 0xd8
  let mut v7: *mut u64; // x21 | x23
  let mut v8: [u8; 16]; // q0 | stack - 0xc7 | stack - 0xc8
  let mut v9: [u8; 16]; // stack - 0x128
  let mut v10: [u8; 16]; // q0 | stack - 0x140 | stack - 0x3a8 | stack - 0x3f0 | stack - 0xd0 | stack - 0xd7
  let mut v11: [u8; 16]; // stack - 0xb8
  let mut v12: u8; // stack - 0x3f0 | w23
  let mut v13: [u8; 16]; // q0 | stack - 0x3c0 | stack - 0x3c8 | stack - 0x3d0 | stack - 0xe0 | x8 | x9
  let mut v14: i64; // stack - 0x520 | x8
  let mut v15: i64; // q0 | stack - 0x510
  let mut v16: *mut (); // d0 | stack - 0x150 | stack - 0xd0 | stack - 0xe0 | x10
  let mut v17: *mut (); // d0 | stack - 0x150 | stack - 0x400 | stack - 0x578 | stack - 0xe0 | x0 | x10 | x22 | x24 | x8 | x9
  let mut v18: u64; // stack - 0x538 | stack - 0x568 | x8 | x9
  let mut v19: [i64; 5]; // stack - 0x4f8 | x9
  let mut v20: [u8; 40]; // stack - 0x4d0
  let mut v21: [u8; 40]; // stack - 0x4a8
  let mut v22: [u8; 40]; // stack - 0x480
  let mut v23: [u8; 48]; // stack - 0x430
  let mut v24: i64; // d0 | stack - 0x518 | x9
  let mut v25: i64; // stack - 0x3a0 | x8 | x9
  let mut v26: [u64; 58]; // stack - 0x380
  let mut v27: *mut (); // d0 | stack - 0x400 | x24 | x8 | x9
  let mut v28: u8; // stack - 0x148 | stack - 0xd8 | w9
  let mut v29: u64; // d0 | stack - 0x508 | w8
  let mut v30: [u8; 16]; // q0 | q1 | stack - 0x3c0 | stack - 0x3d0 | stack - 0x558 | stack - 0xd0 | w8 | x1 | x10 | x20
  let mut v31: *mut u32; // x0 | x25
  let mut v32: i64; // stack - 0x548 | x0 | x11 | x19 | x22 | x8 | x9
  let mut v33: *mut (); // d0 | stack - 0x400 | stack - 0xe0 | x0 | x22 | x24 | x8
  let mut v34: u64; // q0 | stack - 0x138 | x0 | x25
  let mut v35: *mut i64; // x1
  let mut v36: u64; // x1
  let mut v37: *mut i64; // stack - 0x3c8 | stack - 0x550 | x10 | x12 | x14 | x26 | x5 | x6 | x8 | x9
  let mut v38: i64; // d0 | stack - 0x3c8 | stack - 0x3e0 | x11 | x19 | x20 | x22 | x24 | x8
  let mut v39: *mut i64; // x1 | x11 | x20 | x8 | x9
  let mut v40: *mut u32; // stack - 0x530 | stack - 0x558 | x19 | x20 | x8 | x9
  let mut v41: u64; // stack - 0xc0 | x10 | x22 | x8 | x9
  let mut v42: *mut u64; // stack - 0x540 | x19 | x21 | x22 | x8 | x9
  let mut v43: u64; // x8
  let mut v44: u8; // stack - 0x3d8 | w21 | w24 | w9
  let mut v45: u64; // stack - 0x528 | x19 | x23 | x8 | x9
  let mut v46: u64; // stack - 0x528 | stack - 0x538 | stack - 0x568 | x10 | x20 | x25 | x27 | x8 | x9
  let mut v47: *mut u32; // stack - 0x548 | x0 | x10 | x19 | x8 | x9
  let mut v48: *mut u32; // stack - 0x570 | x10 | x8
  let mut v49: u64; // x10
  let mut v50: u64; // x12
  let mut v51: *mut (); // x19
  let mut v52: *mut u32; // stack - 0x530 | stack - 0x558 | stack - 0x560 | x19 | x20 | x21 | x8 | x9
  let mut v53: u64; // stack - 0x148 | x1 | x11 | x12 | x20 | x21 | x25 | x26 | x8 | x9
  let mut v54: *mut u64; // x22
  let mut v55: *mut u64; // x21 | x23
  let mut v56: *mut u32; // x11 | x25 | x9
  let mut v57: *mut i64; // x26
  let mut v58: i64; // q0 | stack - 0x3f8 | stack - 0x540 | x10 | x22
  let mut v59: u64; // q0 | stack - 0x148 | x19 | x8
  let mut v60: *mut (); // stack - 0x578 | x0 | x8
  let mut v61: *mut u32; // stack - 0x560 | x9
  let mut v62: *mut u32; // stack - 0x530 | stack - 0x558 | x19 | x20 | x8 | x9
  let mut v63: u64; // stack - 0x528 | x19 | x23 | x25 | x27 | x8 | x9
  let mut v64: *mut i64; // q0 | stack - 0x500 | x8
  let mut v65: [u8; 16]; // q0 | stack - 0x3d0 | stack - 0x458
  let mut v66: [u8; 16]; // q1 | stack - 0x3c0 | stack - 0x448
  let mut v67: u64; // stack - 0x3b0 | stack - 0x438 | x8
  let mut v68: i64; // q0 | stack - 0x3f8 | stack - 0x540 | stack - 0xd8 | x10
  let mut v69: u8; // stack - 0x3f0 | w23
  let mut v70: [u8; 7]; // stack - 0x3ef
  let mut v71: u8; // stack - 0x3e8
  let mut v72: [u8; 7]; // stack - 0x3e7
  let mut v73: u8; // stack - 0x3e0
  let mut v74: i32; // stack - 0x3df | w14
  let mut v75: u32; // stack - 0x3d8 | stack - 0x3db | w21
  let mut v76: [u8; 7]; // stack - 0x3d7
  let mut v77: [u8; 16]; // q0 | stack - 0x3b0 | stack - 0xc0 | x8
  let mut v78: *mut i64; // stack - 0x398 | stack - 0x500 | x8
  let mut v79: *mut i64; // stack - 0x390 | x11
  let mut v80: u32; // stack - 0x388 | w8
  let mut v81: *mut (); // d0 | d1 | stack - 0x150 | stack - 0x1b0
  let mut v82: u64; // q0 | q1 | stack - 0x1a8
  let mut v83: u64; // stack - 0x130 | stack - 0x190 | x10 | x8
  let mut v84: u32; // stack - 0x188 | w9
  let mut v85: [u8; 3]; // stack - 0x184
  let mut v86: u64; // d0 | stack - 0x180
  let mut v87: u64; // q0 | stack - 0x178
  let mut v88: [u8; 16]; // d1 | q0 | q1 | stack - 0x170
  let mut v89: u64; // stack - 0x160 | x8 | x9
  let mut v90: u8; // stack - 0x148 | stack - 0xc8 | stack - 0xd8 | w9
  let mut v91: [u8; 7]; // stack - 0x147 | stack - 0xc7 | stack - 0xd7
  let mut v92: u8; // stack - 0x140
  let mut v93: [u8; 7]; // stack - 0x13f
  let mut v94: u8; // stack - 0x138 | stack - 0xc8
  let mut v95: i32; // stack - 0x137 | w0
  let mut v96: [u8; 3]; // stack - 0x133
  let mut v97: [u8; 16]; // q0 | stack - 0x130 | stack - 0xc0 | w8 | x8
  let mut v98: u64; // d0 | stack - 0x120
  let mut v99: u64; // q0 | stack - 0x118
  let mut v100: *mut (); // d0 | stack - 0x100 | stack - 0xd0
  let mut v101: u64; // q0 | stack - 0xf8
  let mut v102: u64; // stack - 0xc0 | stack - 0xf0 | x8
  let mut v103: [u8; 7]; // stack - 0x147 | stack - 0xd7
  let mut v104: *mut (); // d0 | stack - 0x140 | stack - 0x150 | stack - 0xd0 | x8
  let mut v105: u8; // stack - 0x138 | stack - 0x148 | stack - 0x3e8 | stack - 0xc8
  let mut v106: [u8; 7]; // stack - 0x147 | stack - 0x3e7 | stack - 0xc7
  let mut v107: u64; // d0 | stack - 0x120 | stack - 0xb0
  let mut v108: u64; // q0 | stack - 0x118 | stack - 0xa8
  let mut v109: u64; // d0 | stack - 0x110 | stack - 0xa0
  let mut v110: u64; // q0 | stack - 0x108 | stack - 0x98
  let mut v111: *mut (); // d0 | stack - 0x100 | stack - 0x90
  let mut v112: u64; // q0 | stack - 0x88 | stack - 0xf8
  let mut v113: u64; // stack - 0x80 | stack - 0xf0 | x8
  
  v18 = 0;
  v62 = 0x8 as *mut u32;
  v63 = 0;
  v37 = *((a1 + 0x20) as *mut *mut i64);
  if *((a1 + 8) as *mut i64) != 0 { // branch-flip
    if v37 != core::ptr::null_mut__ {
// label_105bdc688:
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
// label_105bdc6a0:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1099313d8);
// label_105bdc6ac:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1099313c0);
// label_105bdc6b8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v60);
      v37 = v57;
      /* kuna: unstructured goto to label_105bdc6c4 */ panic!("kuna: unstructured goto to label_105bdc6c4");
    }
    v13._0_8_ = 0;
    v37 = (a1 + 8) as *mut i64;
  }
  else {
    v13._0_8_ = 1;
    if v37 == core::ptr::null_mut__ {
      v13._0_8_ = 2;
    }
  }
  v30._8_4_ = 0;
  v30._0_8_ = a1;
  v13._8_8_ = v37 as u64;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(v13);
  memcpy(&mut v14,v13,0x120);
  if v29 as u32 != 0 {
    loop {
      v37 = (&mut v15)[(v29 as u32) as u64 * 2] as *mut i64;
      if (*v37 != 1 || (v45 = (&mut v29)[(v29 as u32) as u64 * 2], *(&mut v37[0x43] as *mut u32) <= v45)) {
        break;
      }
      v57 = &mut v37[v45 * 0xd + 0x44];
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE4nextB18_(&mut v14);
      if *(&mut v37[v45 * 0xd + 0x44] as *mut u32) & 1 != 0 {
        v38 = v37[v45 * 0xd + 0x4a];
        v75._0_3_ = ((v38 as u64) >> 0x28) as [u8; 3];
        v74 = ((v38 as u64) >> 8) as i32;
        v73 = v38 as u8;
        v76 = ((v37[v45 * 0xd + 0x4b] as u64) >> 8) as [u8; 7];
        v75._3_1_ = v37[v45 * 0xd + 0x4b] as u8;
        v44 = v75._3_1_;
        v58 = v37[v45 * 0xd + 0x47];
        v10._0_16_ = *(&mut v37[v45 * 0xd + 0x48] as *mut [u8; 16]);
        v72 = SUB167(v10._0_16_,9);
        v71 = SUB161(v10._0_16_,8);
        v70 = SUB167(v10._0_16_,1);
        v69 = SUB161(v10._0_16_,0);
        v12 = v69;
        v32 = CONCAT17(v73,v72);
        v38 = *((a0 as i64 + 0x20) as *mut i64);
        v27 = v37[v45 * 0xd + 0x46] as *mut ();
        v68 = v58;
        if *((a0 as i64 + 8) as *mut i64) == 0 {
          /* kuna: unstructured goto to label_105bdb7f4 */ panic!("kuna: unstructured goto to label_105bdb7f4");
        }
        while v38 == 0 {
          v13._0_8_ = 0;
          v38 = a0 as i64 + 8;
// label_105bdb800:
          v30._8_4_ = 0;
          v30._0_8_ = a0 as u64;
          v13._8_8_ = v38;
          v104 = CONCAT71(v70,v69) as *mut ();
          v17 = v27;
          v103 = ((v68 as u64) >> 8) as [u8; 7];
          v28 = v68 as u8;
          v106 = v72;
          v105 = v71;
          v4._1_4_ = v74;
          v4[0] = v73;
          v4._5_4_ = v75;
          v4._9_7_ = v76;
          __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE29seek_to_fragment_at_or_beforeB7_(&mut v16,a0,v13,&mut v17);
          v33 = v27;
          if v97[8] == 0x2 {
// label_105bdbc8c:
            v46 = 3;
            v45 = v63;
            /* kuna: unstructured goto to label_105bdbc94 */ panic!("kuna: unstructured goto to label_105bdbc94");
          }
          if v30._8_4_ == 0 {
            /* kuna: unstructured goto to label_105bdbc8c */ panic!("kuna: unstructured goto to label_105bdbc8c");
          }
          v39 = *(&mut v30[(v30._8_4_ as u32) as u64 * 0x20] as *mut *mut i64);
          if (((*v39 != 1 || (v46 = *(&mut v30[(v30._8_4_ as u32) as u64 * 0x20 + 8] as *mut u64), *(&mut v39[0x43] as *mut u32) <= v46)) || (*(&mut v39[v46 * 0xd + 0x4b] as *mut u8) != v44)) || ((v39[v46 * 0xd + 0x47] != v58 || (*(&mut v39[v46 * 0xd + 0x48] as *mut u8) != v12)))) {
            /* kuna: unstructured goto to label_105bdbc8c */ panic!("kuna: unstructured goto to label_105bdbc8c");
          }
          if v12 & 1 == 0 {
            if (*((v39 as i64 + v46 * 0x68 + 0x241) as *mut i64) == CONCAT17(v71,v70) && *((v39 as i64 + v46 * 0x68 + 0x249) as *mut i64) == CONCAT17(v73,v72)) && *((v39 as i64 + v46 * 0x68 + 0x251) as *mut i32) == v74 {
              /* kuna: unstructured goto to label_105bdb8fc */ panic!("kuna: unstructured goto to label_105bdb8fc");
            }
            /* kuna: unstructured goto to label_105bdbc8c */ panic!("kuna: unstructured goto to label_105bdbc8c");
          }
          if *((v39 as i64 + v46 * 0x68 + 0x249) as *mut i64) != v32 || *((v39 as i64 + v46 * 0x68 + 0x241) as *mut i64) != SUB168(v10._0_16_,1) {
            /* kuna: unstructured goto to label_105bdbc8c */ panic!("kuna: unstructured goto to label_105bdbc8c");
          }
// label_105bdb8fc:
          v51 = v39[v46 * 0xd + 0x46] as *mut ();
          if v27 < v51 {
            /* kuna: unstructured goto to label_105bdbc8c */ panic!("kuna: unstructured goto to label_105bdbc8c");
          }
          v53 = v39[v46 * 0xd + 0x44];
          if v53 != 0 { // branch-flip
            if (-(v53 as i32) as u32) >> 7 & 1 == 0 {
              /* kuna: unstructured goto to label_105bdbc8c */ panic!("kuna: unstructured goto to label_105bdbc8c");
            }
          }
          else {
            v3 = 0;
            if ((v27 as i64 - v51 as i64) as u64) < (v39[v46 * 0xd + 0x45] as u64) {
              v3 = 0xff;
            }
            if !((v3 & 1) as bool) {
              /* kuna: unstructured goto to label_105bdbc8c */ panic!("kuna: unstructured goto to label_105bdbc8c");
            }
          }
          v38 = v39[v46 * 0xd + 0x45];
          v104 = CONCAT71(v70,v69) as *mut ();
          v17 = v27;
          v103 = ((v68 as u64) >> 8) as [u8; 7];
          v28 = v68 as u8;
          v106 = v72;
          v105 = v71;
          v4._1_4_ = v74;
          v4[0] = v73;
          v4._5_4_ = v75;
          v4._9_7_ = v76;
          v46 = v37[v45 * 0xd + 0x4d];
          v39 = v37[v45 * 0xd + 0x4c] as *mut i64;
          if (v37[v45 * 0xd + 0x50] as u64) <= 1 {
            v46 = v37[v45 * 0xd + 0x50];
            v39 = &mut v37[v45 * 0xd + 0x4c];
          }
          v9._8_8_ = 0;
          v9._0_8_ = v97._8_8_;
          v97._0_16_ = v9._0_16_ << 0x40;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&mut v16,v39,&mut v39[v46 * 4]);
          v46 = v63;
          v5._1_7_ = v93;
          v5[0] = v92;
          v5[8] = v94;
          v5._9_4_ = v95;
          v5._13_3_ = v96;
          v81 = v16;
          v82 = CONCAT71(v91,v90);
          v83 = v97._0_8_;
          v16 = v17;
          v91 = v103;
          v90 = v28;
          v93 = ((v104 as u64) >> 8) as [u8; 7];
          v92 = SUB81(v104,0);
          v96 = ((v106 as [u8; 7]) >> 0x20) as [u8; 3];
          v95 = v106 as i32;
          v94 = v105;
          v97._0_16_ = v4._0_16_;
          if v63 == v18 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1S_13RegisterEntryEE8grow_oneB1U_(&mut v18);
          }
          v42 = &mut v62[v46 * 0x1a] as *mut u64;
          v42[2] = v16 as u64;
          v42[3] = CONCAT71(v91,v90);
          v42[4] = CONCAT71(v93,v92);
          v42[5] = CONCAT35(v96,CONCAT41(v95,v94));
          *(&mut v42[6] as *mut [u8; 16]) = v97._0_16_;
          v42[8] = v81 as u64;
          v42[9] = v82;
          v41 = v51 as i64 + (v38 - v33 as i64);
          *v42 = v53;
          v42[1] = v41;
          v42[10] = v5._0_8_;
          v42[0xb] = v5._8_8_;
          v42[0xc] = v83;
          v63 = v46 + 1;
          if v53 & 1 != 0 {
            /* kuna: unstructured goto to label_105bdbb98 */ panic!("kuna: unstructured goto to label_105bdbb98");
          }
          v33 = (v27 as i64 + v41) as *mut ();
          if CARRY8(v27 as u64,v41) {
            /* kuna: unstructured goto to label_105bdbd3c */ panic!("kuna: unstructured goto to label_105bdbd3c");
          }
          v38 = *((a0 as i64 + 0x20) as *mut i64);
          v27 = v33;
          if *((a0 as i64 + 8) as *mut i64) == 0 {
// label_105bdb7f4:
            v13._0_8_ = 1;
            if v38 == 0 {
              v13._0_8_ = 2;
            }
            /* kuna: unstructured goto to label_105bdb800 */ panic!("kuna: unstructured goto to label_105bdb800");
          }
        }
        /* kuna: unstructured goto to label_105bdc688 */ panic!("kuna: unstructured goto to label_105bdc688");
      }
      v13._0_16_ = *(&mut v37[v45 * 0xd + 0x46] as *mut [u8; 16]);
      v30._0_16_ = *(&mut v37[v45 * 0xd + 0x48] as *mut [u8; 16]);
      v77._0_16_ = *(&mut v37[v45 * 0xd + 0x4a] as *mut [u8; 16]);
      __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span18resolve_span_innerNtNtB6_5delta7DeltaIdNtNtB6_7storage16StorageAllocatorB1z_NCINvB2_12resolve_spanB1e_B1z_B1z_E0NCB2c_s_0NCB2c_s0_0EB6_(&mut v17,a0,a1,v13,v37[v45 * 0xd + 0x45],0);
      v33 = v17;
      if v17 == 0xffffffffffffffff as *mut () {
        /* kuna: unstructured goto to label_105bdc63c */ panic!("kuna: unstructured goto to label_105bdc63c");
      }
      v7 = CONCAT71(v103,v28) as *mut u64;
      if v104 != core::ptr::null_mut__ {
        v38 = v104 as i64 * 7;
        v55 = v7;
        loop {
          v44 = *(&mut v55[6] as *mut u8);
          if v44 == 0x2 {
            break;
          }
          v34 = *v55;
          v86 = v55[1];
          v87 = v55[2];
          v88._0_16_ = *(&mut v55[3] as *mut [u8; 16]);
          v89 = v55[5];
          v85 = ((*((v55 as i64 + 0x34) as *mut u32) as u32) >> 8) as [u8; 3];
          v84._0_3_ = *((v55 as i64 + 0x31) as *mut u32) as [u8; 3];
          v84._3_1_ = *((v55 as i64 + 0x34) as *mut u32) as u8;
          v46 = v37[v45 * 0xd + 0x4d];
          v39 = v37[v45 * 0xd + 0x4c] as *mut i64;
          if (v37[v45 * 0xd + 0x50] as u64) <= 1 {
            v46 = v37[v45 * 0xd + 0x50];
            v39 = &mut v37[v45 * 0xd + 0x4c];
          }
          v10._8_8_ = 0;
          v10._0_8_ = v77._8_8_;
          v77._0_16_ = v10._0_16_ << 0x40;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(v13,v39,&mut v39[v46 * 4]);
          v46 = v63;
          v103 = SUB167(v13._0_16_,9);
          v28 = SUB161(v13._0_16_,8);
          v17 = SUB168(v13._0_16_,0);
          v106 = SUB167(v30._0_16_,9);
          v105 = SUB161(v30._0_16_,8);
          v104 = SUB168(v30._0_16_,0);
          v4._0_8_ = v77._0_8_;
          if v63 == v18 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1S_13RegisterEntryEE8grow_oneB1U_(&mut v18);
          }
          v40 = &mut v62[v46 * 0x1a];
          v40[0] = 0;
          v40[1] = 0;
          *(&mut v40[2] as *mut u64) = v34;
          *(&mut v40[4] as *mut u64) = v86;
          *(&mut v40[6] as *mut u64) = v87;
          *(&mut v40[8] as *mut u64) = v88._0_8_;
          *(&mut v40[10] as *mut u64) = v88._8_8_;
          *(&mut v40[0xc] as *mut u64) = v89;
          *(&mut v40[0xe] as *mut u8) = v44;
          *((v40 as i64 + 0x39) as *mut u32) = v84;
          v40[0xf] = CONCAT31(v85,v84._3_1_);
          *(&mut v40[0x10] as *mut *mut ()) = v17;
          *(&mut v40[0x12] as *mut u64) = CONCAT71(v103,v28);
          v8[8] = v105;
          v8._0_8_ = v104 as u64;
          v8._9_7_ = v106;
          *(&mut v40[0x14] as *mut [u8; 16]) = v8._0_16_;
          *(&mut v40[0x18] as *mut u64) = v4._0_8_;
          v63 = v46 + 1;
          v55 = &mut v55[7];
          if !(v55 != &mut v7[v38]) {
            break;
          }
        }
      }
      if v33 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v33 as i64 * 0x38,8);
      }
// label_105bdbb98:
      if !(v29 as u32 != 0) {
        break;
      }
    }
  }
  v46 = v18;
  v40 = v62;
  v45 = v63;
  if 2 <= v63 {
    v53 = v63 + 1;
    v52 = v62;
    loop {
      if (*v52 & 1 != 0 || (CARRY8(*(&mut v52[2] as *mut i64) - 1,*(&mut v52[4] as *mut u64)))) {
        /* kuna: unstructured goto to label_105bdbd3c */ panic!("kuna: unstructured goto to label_105bdbd3c");
      }
      v24 = *(&mut v52[6] as *mut i64);
      v15 = *(&mut v52[8] as *mut i64);
      v29 = *(&mut v52[10] as *mut u64);
      v64 = *(&mut v52[0xc] as *mut *mut i64);
      v19[0] = *(&mut v52[0xe] as *mut i64);
      v13._0_16_ = *(&mut v52[0x1e] as *mut [u8; 16]);
      v30._0_16_ = *(&mut v52[0x22] as *mut [u8; 16]);
      v77._0_16_ = *(&mut v52[0x26] as *mut [u8; 16]);
      v14 = (*(&mut v52[2] as *mut i64) - 1) + *(&mut v52[4] as *mut u64);
      if (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v14,v13) ^ 0xffffffff) & 0xff != 0 {
        /* kuna: unstructured goto to label_105bdbd3c */ panic!("kuna: unstructured goto to label_105bdbd3c");
      }
      v53 -= 1;
      v52 = &mut v52[0x1a];
      v46 = v18;
      v40 = v62;
      v45 = v63;
      if !(3 <= v53) {
        break;
      }
    }
  }
  if v46 == 0xffffffffffffffff {
    return v40 as u64 & 0xff;
  }
  v18 = v46;
  v62 = v40;
  v63 = v45;
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(&mut v14,a0);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v19,a0 as i64 + 0x28);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v20,a0 as i64 + 0x50);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v21,a0 as i64 + 0x78);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v13,a0 as i64 + 200);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v22,a0 as i64 + 0xa0);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v23,a0 as i64 + 0xf0);
  v65._0_16_ = v13._0_16_;
  v66._0_16_ = v30._0_16_;
  v67 = v77._0_8_;
  v52 = core::ptr::null_mut__;
  if v45 != 0 {
    v52 = v40;
  }
  v38 = 0;
  if v45 != 0 {
    v38 = 0x68;
  }
  v27 = core::ptr::null_mut__;
  v68 = 8;
  v70 = 0;
  v69 = 0;
  if v24 != 0 { // branch-flip
    v37 = v57;
    if v64 != core::ptr::null_mut__ {
// label_105bdc6c4:
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992c5c0);
      v39 = v35;
// label_105bdc6dc:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v37,v39,0x1099301d0);
// label_105bdc6ec:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transactiontoo_many_temporary_files_existunexpected_tagVec_is_sized_conservativelyInvalid_UTF8_,0x1c,0x10994f468);
      v53 = v36;
      v41 = v43;
      v57 = v37;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v41,v53,0x1099301d0); // return-dupe
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v57); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v25 = 0;
    v78 = &mut v24;
  }
  else {
    v25 = 1;
    if v64 == core::ptr::null_mut__ {
      v25 = 2;
    }
    v78 = v64;
  }
  v80 = 0;
  v13._0_16_ = ZEXT816(0);
  v79 = &mut v14;
  v77._0_8_ = 2;
  v30._0_16_ = v13._0_16_;
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB1b_7storage16StorageAllocatorE13seek_to_startB1b_(v13);
  v31 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v79) as *mut u32;
  v53 = v80 as u64;
  if v80 != 0 {
    v48 = &mut v40[v45 * 0x1a];
    v61 = (v40 as i64 + v38) as *mut u32;
    loop {
      loop {
        v38 = v53 << 3;
        v42 = v26;
        loop {
          v54 = &mut v42[1];
          v37 = *v42 as *mut i64;
          v39 = (v31[0x86] as u64) as *mut i64;
          if *v31 & 1 != 0 {
            break;
          }
          if v39 <= v37 {
            /* kuna: unstructured goto to label_105bdc6dc */ panic!("kuna: unstructured goto to label_105bdc6dc");
          }
          v32 = *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0) as *mut i64);
          if v32 == 0 {
            /* kuna: unstructured goto to label_105bdc6ec */ panic!("kuna: unstructured goto to label_105bdc6ec");
          }
          v33 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v32,&mut v31[v37 as i64 * 2 + 0x88]) as *mut ();
          if v33 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105bdc5fc */ panic!("kuna: unstructured goto to label_105bdc5fc");
          }
          v32 = *(&mut v31[v37 as i64 * 2 + 0x88] as *mut i64);
          v53 = *((v32 + 0x10) as *mut u64);
          if 0x7fffffffffffffff <= v53 {
            /* kuna: unstructured goto to label_105bdc624 */ panic!("kuna: unstructured goto to label_105bdc624");
          }
          *((v32 + 0x10) as *mut u64) = v53 + 1;
          v31 = *((v32 + 0x28) as *mut *mut u32);
          if v31 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105bdc630 */ panic!("kuna: unstructured goto to label_105bdc630");
          }
          *((v32 + 0x10) as *mut u64) = v53;
          v38 -= 8;
          v42 = v54;
          if v38 == 0 {
            /* kuna: unstructured goto to label_105bdc50c */ panic!("kuna: unstructured goto to label_105bdc50c");
          }
        }
        if v39 <= v37 {
          /* kuna: unstructured goto to label_105bdc524 */ panic!("kuna: unstructured goto to label_105bdc524");
        }
        if v52 != core::ptr::null_mut__ {
          break;
        }
// label_105bdbfc8:
        v31 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v79) as *mut u32;
        if v80 == 0 {
          /* kuna: unstructured goto to label_105bdc50c */ panic!("kuna: unstructured goto to label_105bdc50c");
        }
        v38 = (v80 as u64) << 3;
        v42 = v26;
        loop {
          v54 = &mut v42[1];
          v41 = *v42;
          v53 = v31[0x86] as u64;
          v57 = v37;
          if *v31 & 1 != 0 {
            break;
          }
          if v53 <= v41 {
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v41,v53,0x1099301d0);
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v57);
          }
          v31 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(&mut v31[v41 * 2 + 0x88]) as *mut u32;
          v38 -= 8;
          v42 = v54;
          if v38 == 0 {
            /* kuna: unstructured goto to label_105bdc50c */ panic!("kuna: unstructured goto to label_105bdc50c");
          }
        }
        if v53 <= v41 {
          /* kuna: unstructured goto to label_105bdc6a0 */ panic!("kuna: unstructured goto to label_105bdc6a0");
        }
        if ((v52 != core::ptr::null_mut__ && (*(&mut v52[0xe] as *mut u8) == *(&mut v31[v41 * 0x1a + 0x96] as *mut u8))) && ((*(&mut v52[6] as *mut i64) == *(&mut v31[v41 * 0x1a + 0x8e] as *mut i64) && (*(&mut v52[8] as *mut u8) == *(&mut v31[v41 * 0x1a + 0x90] as *mut u8))))) {
          v38 = *(&mut v31[v41 * 0x1a + 0x88] as *mut i64);
          if *(&mut v52[8] as *mut u8) & 1 == 0 {
            if (*((v52 as i64 + 0x21) as *mut i64) == *((v31 as i64 + v41 * 0x68 + 0x241) as *mut i64) && *((v52 as i64 + 0x29) as *mut i64) == *((v31 as i64 + v41 * 0x68 + 0x249) as *mut i64)) && *((v52 as i64 + 0x31) as *mut i32) == *((v31 as i64 + v41 * 0x68 + 0x251) as *mut i32) {
              /* kuna: unstructured goto to label_105bdc0ac */ panic!("kuna: unstructured goto to label_105bdc0ac");
            }
            /* kuna: unstructured goto to label_105bdc128 */ panic!("kuna: unstructured goto to label_105bdc128");
          }
          if *((v52 as i64 + 0x29) as *mut i64) != *((v31 as i64 + v41 * 0x68 + 0x249) as *mut i64) || *((v52 as i64 + 0x21) as *mut i64) != *((v31 as i64 + v41 * 0x68 + 0x241) as *mut i64) {
            /* kuna: unstructured goto to label_105bdc128 */ panic!("kuna: unstructured goto to label_105bdc128");
          }
// label_105bdc0ac:
          if *(&mut v31[v41 * 0x1a + 0x8c] as *mut u64) < *(&mut v52[4] as *mut u64) {
            /* kuna: unstructured goto to label_105bdc128 */ panic!("kuna: unstructured goto to label_105bdc128");
          }
          v53 = *(&mut v31[v41 * 0x1a + 0x8a] as *mut i64) + *(&mut v31[v41 * 0x1a + 0x8c] as *mut u64);
          v32 = *(v52 as *mut i64);
          v59 = *(&mut v52[2] as *mut i64) + *(&mut v52[4] as *mut u64);
          if v38 != v32 { // branch-flip
            v44 = v38 as u8 - v32 as u8;
// label_105bdc11c:
            if 0x1 <= v44 {
              /* kuna: unstructured goto to label_105bdc128 */ panic!("kuna: unstructured goto to label_105bdc128");
            }
          }
          else if v38 == 0 {
            v44 = v59 < v53;
            if v53 < v59 {
              v44 = 0xff;
            }
            /* kuna: unstructured goto to label_105bdc11c */ panic!("kuna: unstructured goto to label_105bdc11c");
          }
          v47 = &mut v52[0x10];
          v49 = *(&mut v31[v41 * 0x1a + 0xa0] as *mut u64);
          v1 = *(&mut v31[v41 * 0x1a + 0x9a] as *mut u64);
          if v49 <= 1 {
            v1 = v49;
          }
          v50 = *(&mut v52[0x18] as *mut u64);
          v2 = *(&mut v52[0x12] as *mut u64);
          if v50 <= 1 {
            v2 = v50;
          }
          v56 = *(v47 as *mut *mut u32);
          if v1 != v2 { // branch-flip
            if v50 <= 1 {
              v56 = v47;
            }
// label_105bdc2e4:
            v11._8_8_ = 0;
            v11._0_8_ = v4._8_8_;
            v4._0_16_ = v11._0_16_ << 0x40;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&mut v17,v56,&mut v56[v2 * 8]);
            v16 = v104;
            v91 = v106;
            v90 = v105;
            if v38 != *(v52 as *mut i64) { // branch-flip
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E20join_shared_fragment0EB1c_(v13,1,&mut v17);
            }
            else {
              v32 = *(&mut v52[2] as *mut i64);
              v58 = *(&mut v52[4] as *mut i64);
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E20join_shared_fragment0EB1c_(v13,1,&mut v17);
              if v38 == 0 {
                v59 = v58 + v32;
// label_105bdc34c:
                if v59 != v53 {
                  /* kuna: unstructured goto to label_105bdc24c */ panic!("kuna: unstructured goto to label_105bdc24c");
                }
              }
// label_105bdc350:
              v52 = core::ptr::null_mut__;
              if v61 != v48 {
                v52 = v61;
              }
              v38 = 0;
              if v61 != v48 {
                v38 = 0x68;
              }
              v61 = (v61 as i64 + v38) as *mut u32;
            }
          }
          else {
            if v50 <= 1 {
              v56 = v47;
            }
            v47 = *(&mut v31[v41 * 0x1a + 0x98] as *mut *mut u32);
            if v49 <= 1 {
              v47 = &mut v31[v41 * 0x1a + 0x98];
            }
            if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v47,v56,v1) & 1 == 0 {
              /* kuna: unstructured goto to label_105bdc2e4 */ panic!("kuna: unstructured goto to label_105bdc2e4");
            }
            if v38 == v32 {
              if v38 == 0 {
                /* kuna: unstructured goto to label_105bdc34c */ panic!("kuna: unstructured goto to label_105bdc34c");
              }
              /* kuna: unstructured goto to label_105bdc350 */ panic!("kuna: unstructured goto to label_105bdc350");
            }
          }
        }
        else {
// label_105bdc128:
          v16 = *(&mut v31[v41 * 0x1a + 0x8e] as *mut *mut ());
          v59 = *(&mut v31[v41 * 0x1a + 0x90] as *mut u64);
          v91 = (v59 >> 8) as [u8; 7];
          v90 = v59 as u8;
          v10._0_16_ = *(&mut v31[v41 * 0x1a + 0x92] as *mut [u8; 16]);
          v96 = SUB163(v10._0_16_,0xd);
          v95 = SUB164(v10._0_16_,9);
          v94 = SUB161(v10._0_16_,8);
          v93 = SUB167(v10._0_16_,1);
          v92 = SUB161(v10._0_16_,0);
          v53 = *(&mut v31[v41 * 0x1a + 0x9a] as *mut u64);
          v47 = *(&mut v31[v41 * 0x1a + 0x98] as *mut *mut u32);
          if *(&mut v31[v41 * 0x1a + 0xa0] as *mut u64) <= 1 {
            v53 = *(&mut v31[v41 * 0x1a + 0xa0] as *mut u64);
            v47 = &mut v31[v41 * 0x1a + 0x98];
          }
          if v53 != 0 {
            v38 = v53 << 5;
            if v59 & 1 != 0 { // branch-flip
              v37 = (v47 as i64 + 9) as *mut i64;
              loop {
                if ((*((v37 as i64 + -9) as *mut *mut ()) == v16 && (*((v37 as i64 + -1) as *mut u8) == v90)) && (v37[1] == SUB168(v10._0_16_,1) && *v37 == CONCAT17(v92,v91))) {
                  /* kuna: unstructured goto to label_105bdc24c */ panic!("kuna: unstructured goto to label_105bdc24c");
                }
                v37 = &mut v37[4];
                v38 -= 0x20;
                if !(v38 != 0) {
                  break;
                }
              }
            }
            else {
              v37 = (v47 as i64 + 9) as *mut i64;
              loop {
                if ((*((v37 as i64 + -9) as *mut *mut ()) == v16 && (*((v37 as i64 + -1) as *mut u8) == v90)) && ((*v37 == CONCAT17(v92,v91) && v37[1] == SUB168(v10._0_16_,1)) && *(&mut v37[2] as *mut i32) == v95)) {
                  /* kuna: unstructured goto to label_105bdc24c */ panic!("kuna: unstructured goto to label_105bdc24c");
                }
                v37 = &mut v37[4];
                v38 -= 0x20;
                if !(v38 != 0) {
                  break;
                }
              }
            }
          }
          v10._0_16_ = *((v31 as i64 + v41 * 0x68 + 0x241) as *mut [u8; 16]);
          v104 = SUB168(v10._0_16_,7);
          v103 = SUB167(v10._0_16_,0);
          v106 = ((*(&mut v31[v41 * 0x1a + 0x94] as *mut u64) as u64) >> 8) as [u8; 7];
          v105 = *(&mut v31[v41 * 0x1a + 0x94] as *mut u64) as u8;
          v28 = v90;
          v17 = v16;
          v34 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_14fragment_index8FragmentNtNtB7_5delta7DeltaIdENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E8make_mutB7_(v79);
          v37 = core::ptr::null_mut__;
          if v25 != 2 {
            v37 = &mut v25;
          }
          __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB16_7storage16StorageAllocatorE11update_withNCNvMs6_B14_INtB14_13FragmentIndexB1R_B2e_E28converge_resolved_visibilitys0_0EB16_(v34,v26,v80,&mut v17,1,v37);
        }
// label_105bdc24c:
        __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB1b_7storage16StorageAllocatorE4nextB1b_(v13);
        v31 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v79) as *mut u32;
// label_105bdc508:
        v53 = v80 as u64;
        if v80 == 0 {
          /* kuna: unstructured goto to label_105bdc50c */ panic!("kuna: unstructured goto to label_105bdc50c");
        }
      }
      v31 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v79) as *mut u32;
      if v80 == 0 {
        break;
      }
      v38 = (v80 as u64) << 3;
      v42 = v26;
      loop {
        v54 = &mut v42[1];
        v37 = *v42 as *mut i64;
        v39 = (v31[0x86] as u64) as *mut i64;
        if *v31 & 1 != 0 {
          break;
        }
        if v39 <= v37 {
          /* kuna: unstructured goto to label_105bdc6dc */ panic!("kuna: unstructured goto to label_105bdc6dc");
        }
        v32 = *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0) as *mut i64);
        if v32 == 0 {
          /* kuna: unstructured goto to label_105bdc6ec */ panic!("kuna: unstructured goto to label_105bdc6ec");
        }
        v33 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v32,&mut v31[v37 as i64 * 2 + 0x88]) as *mut ();
        if v33 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105bdc5fc */ panic!("kuna: unstructured goto to label_105bdc5fc");
        }
        v32 = *(&mut v31[v37 as i64 * 2 + 0x88] as *mut i64);
        v53 = *((v32 + 0x10) as *mut u64);
        if 0x7fffffffffffffff <= v53 {
          /* kuna: unstructured goto to label_105bdc624 */ panic!("kuna: unstructured goto to label_105bdc624");
        }
        *((v32 + 0x10) as *mut u64) = v53 + 1;
        v31 = *((v32 + 0x28) as *mut *mut u32);
        if v31 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105bdc630 */ panic!("kuna: unstructured goto to label_105bdc630");
        }
        *((v32 + 0x10) as *mut u64) = v53;
        v38 -= 8;
        v42 = v54;
        if v38 == 0 {
          /* kuna: unstructured goto to label_105bdc50c */ panic!("kuna: unstructured goto to label_105bdc50c");
        }
      }
      v57 = v37;
      if v39 <= v37 {
        /* kuna: unstructured goto to label_105bdc6ac */ panic!("kuna: unstructured goto to label_105bdc6ac");
      }
      if ((*(&mut v31[v37 as i64 * 0x1a + 0x96] as *mut u8) == *(&mut v52[0xe] as *mut u8) && (*(&mut v31[v37 as i64 * 0x1a + 0x8e] as *mut i64) == *(&mut v52[6] as *mut i64))) && (*(&mut v31[v37 as i64 * 0x1a + 0x90] as *mut u8) == *(&mut v52[8] as *mut u8))) {
        if *(&mut v31[v37 as i64 * 0x1a + 0x90] as *mut u8) & 1 == 0 {
          if (*((v31 as i64 + v37 as i64 * 0x68 + 0x241) as *mut i64) == *((v52 as i64 + 0x21) as *mut i64) && *((v31 as i64 + v37 as i64 * 0x68 + 0x249) as *mut i64) == *((v52 as i64 + 0x29) as *mut i64)) && *((v31 as i64 + v37 as i64 * 0x68 + 0x251) as *mut i32) == *((v52 as i64 + 0x31) as *mut i32) {
            /* kuna: unstructured goto to label_105bdbf90 */ panic!("kuna: unstructured goto to label_105bdbf90");
          }
          /* kuna: unstructured goto to label_105bdbfb0 */ panic!("kuna: unstructured goto to label_105bdbfb0");
        }
        if *((v31 as i64 + v37 as i64 * 0x68 + 0x249) as *mut i64) != *((v52 as i64 + 0x29) as *mut i64) || *((v31 as i64 + v37 as i64 * 0x68 + 0x241) as *mut i64) != *((v52 as i64 + 0x21) as *mut i64) {
          /* kuna: unstructured goto to label_105bdbfb0 */ panic!("kuna: unstructured goto to label_105bdbfb0");
        }
// label_105bdbf90:
        v53 = *(&mut v52[4] as *mut u64) - *(&mut v31[v37 as i64 * 0x1a + 0x8c] as *mut u64);
        if (*(&mut v52[4] as *mut u64) < *(&mut v31[v37 as i64 * 0x1a + 0x8c] as *mut u64) || v53 == 0 || (*(&mut v31[v37 as i64 * 0x1a + 0x88] as *mut i64) == 0 && *(&mut v31[v37 as i64 * 0x1a + 0x8a] as *mut u64) <= v53)) {
          /* kuna: unstructured goto to label_105bdbfb0 */ panic!("kuna: unstructured goto to label_105bdbfb0");
        }
        v41 = *(&mut v31[v37 as i64 * 0x1a + 0x9a] as *mut u64);
        v47 = *(&mut v31[v37 as i64 * 0x1a + 0x98] as *mut *mut u32);
        if *(&mut v31[v37 as i64 * 0x1a + 0xa0] as *mut u64) <= 1 {
          v41 = *(&mut v31[v37 as i64 * 0x1a + 0xa0] as *mut u64);
          v47 = &mut v31[v37 as i64 * 0x1a + 0x98];
        }
        v57 = (v41 * 0x20) as *mut i64;
        if 2 <= v41 { // branch-flip
          if v41 >> 0x3b != 0 || (0x7ffffffffffffff8 as *mut i64) < v57 {
            /* kuna: unstructured goto to label_105bdc6b8 */ panic!("kuna: unstructured goto to label_105bdc6b8");
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v60 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,8) as *mut ();
          if v60 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v57);
          }
          memcpy(v60,v47,v57 as u64);
          v4._0_8_ = v41;
          v17 = v60;
          v42 = &mut v28 as *mut u64;
        }
        else {
          memcpy(&mut v17,v47,v57 as u64);
          v42 = v4 as *mut u64;
        }
        *v42 = v41;
        v34 = *(&mut v31[v37 as i64 * 0x1a + 0x8e] as *mut u64);
        v97._0_16_ = *(&mut v31[v37 as i64 * 0x1a + 0x90] as *mut [u8; 16]);
        v93 = ((*(&mut v31[v37 as i64 * 0x1a + 0x8c] as *mut u64) as u64) >> 8) as [u8; 7];
        v92 = *(&mut v31[v37 as i64 * 0x1a + 0x8c] as *mut u64) as u8;
        v96 = ((v34 as u64) >> 0x28) as [u8; 3];
        v95 = ((v34 as u64) >> 8) as i32;
        v94 = v34 as u8;
        v98 = *(&mut v31[v37 as i64 * 0x1a + 0x94] as *mut u64);
        v99 = *(&mut v31[v37 as i64 * 0x1a + 0x96] as *mut u64);
        v6[8] = v28;
        v6._0_8_ = v17 as u64;
        v6._9_7_ = v103;
        v101 = CONCAT71(v106,v105);
        v100 = v104;
        v102 = v4._0_8_;
        v16 = core::ptr::null_mut__;
        v91 = (v53 >> 8) as [u8; 7];
        v90 = v53 as u8;
        v17 = *(&mut v31[v37 as i64 * 0x1a + 0x8e] as *mut *mut ());
        v103 = ((*(&mut v31[v37 as i64 * 0x1a + 0x90] as *mut u64) as u64) >> 8) as [u8; 7];
        v28 = *(&mut v31[v37 as i64 * 0x1a + 0x90] as *mut u64) as u8;
        v10._0_16_ = *(&mut v31[v37 as i64 * 0x1a + 0x92] as *mut [u8; 16]);
        v106 = SUB167(v10._0_16_,9);
        v105 = SUB161(v10._0_16_,8);
        v104 = SUB168(v10._0_16_,0);
        __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteB7_(&mut v16,&mut v17);
        v34 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_14fragment_index8FragmentNtNtB7_5delta7DeltaIdENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E8make_mutB7_(v79);
        v37 = core::ptr::null_mut__;
        if v25 != 2 {
          v37 = &mut v25;
        }
        __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB16_7storage16StorageAllocatorE11update_withNCNvMs6_B14_INtB14_13FragmentIndexB1R_B2e_E24converge_fragment_prefix0EB16_(v34,v26,v80,v53,&mut v27,1,v37);
        v107 = v98;
        v108 = v99;
        v109 = v6._0_8_;
        v110 = v6._8_8_;
        v111 = v100;
        v112 = v101;
        v113 = v102;
        v17 = v16;
        v103 = v91;
        v28 = v90;
        v104 = CONCAT71(v93,v92) as *mut ();
        v106 = (CONCAT35(v96,CONCAT41(v95,v94)) >> 8) as [u8; 7];
        v105 = v94;
        v4._0_16_ = v97._0_16_;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11extend_withAB17_j1_EB1c_(v13,&mut v17,1);
        v31 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v79) as *mut u32;
        /* kuna: unstructured goto to label_105bdc508 */ panic!("kuna: unstructured goto to label_105bdc508");
      }
// label_105bdbfb0:
      if __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE24converge_fragment_prefixB7_(v13,v52,1,&mut v27) & 1 == 0 {
        /* kuna: unstructured goto to label_105bdbfc8 */ panic!("kuna: unstructured goto to label_105bdbfc8");
      }
      v52 = core::ptr::null_mut__;
      if v61 != v48 {
        v52 = v61;
      }
      v38 = 0;
      if v61 != v48 {
        v38 = 0x68;
      }
      v61 = (v61 as i64 + v38) as *mut u32;
      v31 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v79) as *mut u32;
      v53 = v80 as u64;
      if !(v80 != 0) {
        break;
      }
    }
  }
// label_105bdc50c:
  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1091c1ef0 as *mut u8,0x28,0x1099301e8);
// label_105bdc524:
  v103 = ((v68 as u64) >> 8) as [u8; 7];
  v28 = v68 as u8;
  v17 = v27;
  v104 = CONCAT71(v70,v69) as u64;
  __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE23record_new_fragment_idsINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_10FragmentIdB15_EEEB8_(&mut v14,&mut v17);
  memcpy(v13,&mut v14,0x118);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a0 as i64 + 0x28);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a0 as i64 + 0x50);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a0 as i64 + 0x78);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB1t_7storage16StorageAllocatorEEB1t_(a0 as i64 + 0xa0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a0 as i64 + 200);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a0 as i64 + 0xf0);
  memcpy(a0,v13,0x118);
  if v45 != 0 {
    v42 = &mut v40[0x18] as *mut u64;
    loop {
      if 2 <= *v42 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42[-4],*v42 << 5,8);
      }
      v42 = &mut v42[0xd];
      v45 -= 1;
      if !(v45 != 0) {
        break;
      }
    }
  }
  if v46 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v46 * 0x68,8);
    return 0xff;
  }
  return 0xff;
// label_105bdbd3c:
  v46 = 6;
  v45 = v63;
  /* kuna: unstructured goto to label_105bdbc94 */ panic!("kuna: unstructured goto to label_105bdbc94");
// label_105bdc5fc:
  v17 = v33;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_state_,0x2b,&mut v17,0x10994d4c0,0x10994d320);
// label_105bdc624:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
// label_105bdc630:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10994d338);
// label_105bdc63c:
  v46 = v28 as u64;
  v45 = v63;
// label_105bdbc94:
  v63 = v45;
  if v45 != 0 {
    v42 = &mut v62[0x18] as *mut u64;
    loop {
      if 2 <= *v42 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42[-4],*v42 << 5,8);
      }
      v42 = &mut v42[0xd];
      v45 -= 1;
      if !(v45 != 0) {
        break;
      }
    }
  }
  if v18 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,v18 * 0x68,8);
  }
  return v46;
}