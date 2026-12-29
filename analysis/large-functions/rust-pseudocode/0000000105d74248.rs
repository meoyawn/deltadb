// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105d74248
// Symbol: __RNvMsa_NtCs3D23YHuNlAj_7deltadb8worktreeINtNtB7_7history16WorktreeSnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtBF_12WorktreeFileE13changes_since
// Demangled: <deltadb::history::WorktreeSnapshot<delta_collections::allocator::ArcAllocator, deltadb::history::WorktreeFile>>::changes_since

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsa_NtCs3D23YHuNlAj_7deltadb8worktreeINtNtB7_7history16WorktreeSnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtBF_12WorktreeFileE13changes_since(mut a0: *mut i64, mut a1: *mut (), mut a2: *mut ())
{
  let mut v1: *mut i64; // x0
  let mut v2: u8; // stack - 0x1fc0 | stack - 0x2010 | w21 | w22 | w8 | w9
  let mut v3: u8; // stack - 0x1fb8 | w20
  let mut v4: u8; // w27
  let mut v5: u32; // w10
  let mut v6: i32; // tmp
  let mut v7: *mut u8; // x8 | x9
  let mut v8: [u8; 16]; // q0 | stack - 0x20b1 | stack - 0x20b8 | stack - 0x20bf | stack - 0x20c0
  let mut v9: [u8; 16]; // q0 | q1 | ram 0x109939338 | stack - 0x2010 | stack - 0x2030 | stack - 0x2088 | stack - 0x2089 | stack - 0x2090 | stack - 0x2091 | stack - 0x20c0 | stack - 0x5650
  let mut v10: [u8; 16]; // q0 | stack - 0x2020 | stack - 0x2080 | stack - 0x2081 | x11 | x8
  let mut v11: [u8; 16]; // q0 | stack - 0x1f58 | stack - 0x2080 | stack - 0x2081 | x9
  let mut v12: [u8; 16]; // q0 | stack - 0x2037 | stack - 0x2038 | stack - 0x203f | stack - 0x2040 | stack - 0x20c0 | w9
  let mut v13: [u8; 16]; // q0 | q1 | q3 | ram 0x109939338 | stack - 0x1fa0 | stack - 0x1fc0 | stack - 0x2000 | stack - 0x2008 | stack - 0x2037 | stack - 0x2038 | stack - 0x203f | stack - 0x2040 | stack - 0x20b0 | stack - 0x20c0 | stack - 0x4041 | stack - 0x40f0 | stack - 0x5650 | w9
  let mut v14: [u8; 16]; // q0 | stack - 0x1fb1 | stack - 0x1fb7 | stack - 0x1fb8 | stack - 0x1fb9 | stack - 0x1fbf | stack - 0x1fc0 | stack - 0x2008 | stack - 0x2010
  let mut v15: [u8; 16]; // q0 | stack - 0x1fb1 | stack - 0x1fb7 | stack - 0x1fb8 | stack - 0x1fb9 | stack - 0x1fbf | stack - 0x1fc0 | stack - 0x2008 | stack - 0x2010
  let mut v16: [u8; 16]; // d0 | q0 | stack - 0x1f80 | stack - 0x1f88 | stack - 0x1f91 | stack - 0x1f98 | stack - 0x1f99 | stack - 0x1f9c | stack - 0x1fa0 | stack - 0x1fe8 | stack - 0x1ff0 | x8 | x9
  let mut v17: [u8; 16]; // d0 | q0 | stack - 0x1f88 | stack - 0x1f8f | stack - 0x1f90 | stack - 0x1ff0
  let mut v18: [u8; 15]; // tmp
  let mut v19: [u8; 15]; // tmp
  let mut v20: u64; // q1 | q2 | ram 0x10994f740 | stack - 0x5698
  let mut v21: u64; // stack - 0x40e8 | stack - 0x56a8 | x28 | x8
  let mut v22: *mut [u8; 16]; // stack - 0x1f90 | x11
  let mut v23: u8; // stack - 0x1fc0 | stack - 0x2010 | stack - 0x20c0 | w21 | w8
  let mut v24: [u8; 32]; // stack - 0x5638
  let mut v25: u8; // stack - 0x2008 | stack - 0x2040 | stack - 0x20a1 | w8 | w9
  let mut v26: i64; // d0 | stack - 0x1fb7 | stack - 0x20c0 | stack - 0x4050
  let mut v27: [u32; 14]; // stack - 0x5108
  let mut v28: u8; // stack - 0x1fc0 | stack - 0x2010 | w21 | w8
  let mut v29: [u8; 16]; // d1 | d2 | q0 | q1 | q2 | ram 0x109939338 | ram 0x10994f728 | ram 0x10994f730 | stack - 0x40c8 | stack - 0x40d0 | stack - 0x40e8 | stack - 0x40f0 | stack - 0x5650 | stack - 0x5688 | stack - 0x5690 | x27 | x9
  let mut v30: [u8; 16]; // d1 | d2 | q0 | q1 | q2 | ram 0x109939338 | ram 0x10994f728 | ram 0x10994f730 | stack - 0x40c8 | stack - 0x40d0 | stack - 0x40e8 | stack - 0x40f0 | stack - 0x5650 | stack - 0x5668 | stack - 0x5688 | stack - 0x5690 | stack - 0x56a8 | x20 | x24 | x28 | x8 | x9
  let mut v31: u8; // stack - 0x2040 | stack - 0x20c0 | w8 | w9
  let mut v32: i64; // d0 | stack - 0x4068 | x8
  let mut v33: i64; // d1 | stack - 0x4090 | stack - 0x5650 | x9
  let mut v34: u64; // stack - 0x40a8 | x8 | x9
  let mut v35: u8; // stack - 0x1fb8 | stack - 0x2008 | stack - 0x2060 | w20
  let mut v36: u8; // stack - 0x1fb8 | stack - 0x2008 | stack - 0x2040
  let mut v37: [u8; 16]; // q0 | ram 0x109939338 | stack - 0x20e0 | stack - 0x5650 | x28 | x8
  let mut v38: [u8; 16]; // q0 | ram 0x109939338 | stack - 0x2100 | stack - 0x5650
  let mut v39: u8; // stack - 0x2000 | stack - 0x2038 | stack - 0x2099
  let mut v40: [u8; 17]; // stack - 0x71
  let mut v41: [u64; 79]; // stack - 0x5608
  let mut v42: [u64; 79]; // stack - 0x5380
  let mut v43: i64; // stack - 0x2068 | x9
  let mut v44: i64; // d0 | stack - 0x1fc0 | stack - 0x1fd8 | x8
  let mut v45: [u8; 104]; // stack - 0x50c8
  let mut v46: [u8; 6056]; // stack - 0x38c0
  let mut v47: bool; // stack - 0x5650 | tmpzr | w12 | zr
  let mut v48: i64; // d0 | stack - 0x20a0 | stack - 0x4030 | stack - 0x40a0 | tmp_ldxn | x11 | x20 | x21 | x25 | x8 | x9
  let mut v49: *mut i64; // stack - 0x2038 | stack - 0x40d0 | stack - 0x5668 | x0 | x10 | x21 | x24 | x28 | x8 | x9
  let mut v50: *mut u8; // stack - 0x56a0 | x0 | x10 | x13 | x8
  let mut v51: i64; // x1
  let mut v52: u64; // stack - 0x2010 | x8
  let mut v53: *mut u64; // x19 | x21 | x8
  let mut v54: *mut u8; // stack - 0x5690 | x11 | x27 | x8
  let mut v55: *mut i64; // x19 | x20 | x8 | x9
  let mut v56: *mut i64; // stack - 0x40d0 | stack - 0x5668 | x21 | x24 | x28 | x8 | x9
  let mut v57: i64; // d0 | q0 | q1 | ram 0x109939350 | stack - 0x2030 | stack - 0x20c8 | stack - 0x40b8 | stack - 0x40d8 | stack - 0x5658 | tmp_ldxn | x10 | x19 | x20 | x23 | x8 | x9
  let mut v58: *mut [u8; 16]; // stack - 0x1f90 | x11
  let mut v59: u64; // d0 | d1 | d2 | q0 | ram 0x10994f728 | stack - 0x1faf | stack - 0x1fb8 | stack - 0x1fc0 | stack - 0x2098 | stack - 0x4040 | stack - 0x40d0 | stack - 0x40f0 | stack - 0x5690 | x21
  let mut v60: u64; // stack - 0x1fe8 | stack - 0x4098 | x10 | x19 | x21 | x9
  let mut v61: *mut i64; // x19 | x20 | x24 | x9
  let mut v62: i64; // q0 | q1 | ram 0x109939350 | stack - 0x40a0 | stack - 0x5658 | tmp_ldxn | x1 | x10 | x20 | x24 | x8
  let mut v63: u64; // stack - 0x2018 | stack - 0x4098 | x10 | x11 | x12 | x25
  let mut v64: u64; // stack - 0x40c8 | x10 | x11 | x19 | x20 | x27 | x8
  let mut v65: u64; // d0 | stack - 0x20c0 | stack - 0x4050
  let mut v66: u64; // d0 | d1 | ram 0x109939348 | stack - 0x1fc0 | stack - 0x20a0 | stack - 0x5660
  let mut v67: u64; // d1 | q0 | q1 | q2 | ram 0x10994f730 | stack - 0x1fa7 | stack - 0x2090 | stack - 0x40c8 | stack - 0x40e8 | stack - 0x5688
  let mut v68: u64; // d1 | stack - 0x20b0 | stack - 0x40f0 | stack - 0x5668 | x20 | x24 | x9
  let mut v69: u64; // d1 | d2 | q1 | ram 0x10994f738 | stack - 0x2088 | stack - 0x56a0
  let mut v70: i64; // d1 | stack - 0x5650
  let mut v71: i64; // q1 | stack - 0x5648
  let mut v72: u32; // stack - 0x5618 | w20
  let mut v73: u32; // stack - 0x5390 | w20
  let mut v74: u64; // stack - 0x5060
  let mut v75: u64; // stack - 0x4100 | x10 | x8 | x9
  let mut v76: u64; // d0 | d1 | d2 | ram 0x109939348 | ram 0x10994f738 | stack - 0x40e0 | stack - 0x40e8 | stack - 0x5660 | stack - 0x56a0 | stack - 0x56a8 | x28 | x8
  let mut v77: i64; // q0 | q1 | q2 | ram 0x109939350 | ram 0x10994f740 | stack - 0x40d8 | stack - 0x5658 | stack - 0x5698 | x20
  let mut v78: u64; // d0 | d1 | d2 | ram 0x109939348 | ram 0x10994f738 | stack - 0x40c0 | stack - 0x40c8 | stack - 0x5660 | stack - 0x56a0 | x27 | x8
  let mut v79: i64; // q0 | q1 | q2 | ram 0x109939350 | ram 0x10994f740 | stack - 0x40b8 | stack - 0x5658 | stack - 0x5698 | x20
  let mut v80: i64; // stack - 0x40a0 | x20 | x8
  let mut v81: u64; // stack - 0x4098 | x1 | x10 | x19 | x21 | x25 | x8
  let mut v82: i64; // q1 | stack - 0x4088 | stack - 0x5648 | x9
  let mut v83: u64; // d0 | d1 | ram 0x109939348 | stack - 0x4080 | stack - 0x5660
  let mut v84: i64; // q0 | q1 | ram 0x109939350 | stack - 0x4078 | stack - 0x5658
  let mut v85: *mut i64; // q0 | stack - 0x4060 | x8
  let mut v86: u64; // stack - 0x1fb0 | stack - 0x4058 | x2 | x8 | x9
  let mut v87: [u8; 7]; // stack - 0x20b8 | stack - 0x4048
  let mut v88: u8; // stack - 0x20b1 | stack - 0x4041
  let mut v89: u8; // stack - 0x4040 | w8
  let mut v90: [u8; 6]; // stack - 0x403f
  let mut v91: u8; // stack - 0x4039
  let mut v92: [u8; 7]; // stack - 0x4038
  let mut v93: u8; // stack - 0x20a1 | stack - 0x4031
  let mut v94: i64; // stack - 0x1fa0 | stack - 0x20a0 | stack - 0x4030 | x8 | x9
  let mut v95: i64; // stack - 0x4020 | x8
  let mut v96: u32; // stack - 0x3920
  let mut v97: u64; // stack - 0x2118 | x9
  let mut v98: u64; // d0 | d1 | ram 0x109939348 | stack - 0x20f0 | stack - 0x5660
  let mut v99: i64; // q0 | q1 | ram 0x109939350 | stack - 0x20e8 | stack - 0x5658
  let mut v100: u64; // d0 | d1 | ram 0x109939348 | stack - 0x20d0 | stack - 0x5660
  let mut v101: i64; // q0 | q1 | ram 0x109939350 | stack - 0x20c8 | stack - 0x5658 | x23
  let mut v102: [u8; 7]; // stack - 0x203f | stack - 0x20bf
  let mut v103: [u8; 7]; // stack - 0x2057 | stack - 0x20b8 | stack - 0x4048
  let mut v104: u8; // stack - 0x20b1 | stack - 0x4041
  let mut v105: [u8; 7]; // stack - 0x20b0
  let mut v106: u8; // stack - 0x20a9
  let mut v107: [u8; 7]; // stack - 0x20a8
  let mut v108: u8; // stack - 0x20a1
  let mut v109: [u8; 7]; // stack - 0x20a0
  let mut v110: u8; // stack - 0x2099
  let mut v111: [u8; 7]; // stack - 0x2098
  let mut v112: u8; // stack - 0x2091
  let mut v113: [u8; 7]; // stack - 0x2090
  let mut v114: u8; // stack - 0x2089
  let mut v115: [u8; 7]; // stack - 0x2088
  let mut v116: u8; // stack - 0x2081
  let mut v117: [u8; 15]; // stack - 0x2080
  let mut v118: u8; // stack - 0x2060 | w8
  let mut v119: [u8; 7]; // stack - 0x205f
  let mut v120: u8; // stack - 0x2058
  let mut v121: [u8; 7]; // stack - 0x2057 | stack - 0x20b8
  let mut v122: u8; // stack - 0x2050 | stack - 0x20b1
  let mut v123: [u8; 7]; // stack - 0x204f | stack - 0x20b0
  let mut v124: u64; // q0 | stack - 0x1fa0 | stack - 0x2048 | x8
  let mut v125: [u8; 7]; // stack - 0x2007 | stack - 0x203f | stack - 0x20a0
  let mut v126: [u8; 7]; // stack - 0x2037 | stack - 0x2098
  let mut v127: u8; // stack - 0x2030 | stack - 0x2091
  let mut v128: i32; // stack - 0x202f | w13
  let mut v129: [u8; 3]; // stack - 0x202b
  let mut v130: u64; // stack - 0x2028
  let mut v131: [u8; 7]; // stack - 0x200f
  let mut v132: [u8; 7]; // stack - 0x2007 | stack - 0x203f
  let mut v133: u8; // stack - 0x2000 | stack - 0x2038
  let mut v134: i32; // stack - 0x1fff | w12
  let mut v135: [u8; 3]; // stack - 0x1ffb
  let mut v136: u64; // q1 | stack - 0x1ff8
  let mut v137: u64; // q0 | stack - 0x1fb8 | stack - 0x1fd0
  let mut v138: u64; // stack - 0x1fb0 | stack - 0x1fc8 | x8
  let mut v139: [u8; 6]; // stack - 0x1fbf
  let mut v140: u8; // stack - 0x1fb9 | stack - 0x20c0
  let mut v141: [u8; 6]; // stack - 0x1fb7
  let mut v142: u8; // stack - 0x1fb1 | stack - 0x20b1 | stack - 0x4041
  let mut v143: u32; // stack - 0x1faf | stack - 0x1fb0 | w9
  let mut v144: u32; // stack - 0x1fac
  let mut v145: u8; // stack - 0x1fa8 | stack - 0x2010 | stack - 0x2050 | stack - 0x4041
  let mut v146: [u8; 6]; // stack - 0x1fa7
  let mut v147: u8; // stack - 0x1fa1 | stack - 0x20a1 | stack - 0x4031
  let mut v148: u32; // stack - 0x1fa0
  let mut v149: u32; // stack - 0x1f9c
  let mut v150: [u8; 7]; // stack - 0x1f98
  let mut v151: u8; // stack - 0x1f91
  let mut v152: u8; // stack - 0x1f90
  let mut v153: [u8; 7]; // stack - 0x1f8f
  let mut v154: u64; // d0 | stack - 0x1f88 | stack - 0x1ff0
  let mut v155: i64; // d0 | q0 | stack - 0x1f80 | stack - 0x1fb0 | stack - 0x1fe8 | x8
  let mut v156: u64; // d0 | q0 | stack - 0x1f78
  let mut v157: i64; // d0 | q0 | stack - 0x1f70 | stack - 0x1fb0 | x8
  let mut v158: u64; // d0 | q0 | stack - 0x1f68
  let mut v159: u64; // d0 | q0 | stack - 0x1f60
  let mut v160: u32; // stack - 0x1d18
  let mut v161: u64; // stack - 0x1d10
  let mut v162: i64; // stack - 0x1cf8 | stack - 0x1fa8 | x9
  let mut v163: u64; // stack - 0x1cf0
  let mut v164: u32; // stack - 0x1c18
  let mut v165: u8; // stack - 0x1c08
  let mut v166: i64; // stack - 0x1be8 | stack - 0x1fa8 | x9
  let mut v167: u64; // stack - 0x1be0
  let mut v168: u32; // stack - 0x1a90
  let mut v169: u32; // stack - 0x1890
  let mut v170: u64; // stack - 0xa88
  let mut v171: u8; // stack - 0xa80
  let mut v172: u64; // stack - 0x88
  let mut v173: u8; // stack - 0x80
  
  v74 = 0;
  v162 = *((a2 as i64 + 0x110) as *mut i64) + 0x10;
  v147 = ((v162 as u64) >> 0x38) as u8;
  v146 = ((v162 as u64) >> 8) as [u8; 6];
  v145 = v162 as u8;
  v168 = 0;
  v155 = *((a1 as i64 + 0x110) as *mut i64) + 0x10;
  v170 = 0;
  v144 = ((v155 as u64) >> 0x20) as u32;
  v143 = v155 as u32;
  v140 = 0;
  v139 = 0;
  v23 = 0;
  v171 = 0;
  v151 = 0xff;
  v150 = 0xffffffffffffff;
  v156 = 0;
  v148 = 1;
  v161 = 0xffffffffffffffff;
  v163 = 0;
  v160 = 1;
  __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB1k_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB1k_9file_tree9EntryPathENtNtB7_9allocator12ArcAllocatorE7advanceB1k_(&mut v23);
  memcpy(v24,&mut v23,0x1548);
  v62 = dat_109939350;
  v66 = dat_109939348;
  v9._0_16_ = dat_109939338;
  v30._0_16_ = dat_109939338;
  v76 = dat_109939348;
  v77 = dat_109939350;
  v29._0_16_ = dat_109939338;
  v78 = dat_109939348;
  v79 = dat_109939350;
  if v27[0] <= v75 { // branch-flip
    v57 = 0;
    v64 = 0;
    v49 = 0x1091d7bc0 as *mut i64;
  }
  else {
    loop {
      v54 = &mut v25;
      v61 = *(&mut v45[v75 * 0x40 + -8] as *mut *mut i64);
      v2 = v45[v75 * 0x40];
      v64 = v61[5];
      v49 = v61[4] as *mut i64;
      if (v61[3] as u64) <= 1 {
        v64 = v61[3];
        v49 = &mut v61[4];
      }
      v57 = v64 * 0x58;
      v22 = &mut v49[-0xb] as *mut [u8; 16];
      loop {
        v58 = v22;
        if v57 == 0 {
          /* kuna: unstructured goto to label_105d7440c */ panic!("kuna: unstructured goto to label_105d7440c");
        }
        v22 = (v58[5] as i64 + 8) as *mut [u8; 16];
        v57 -= 0x58;
        if !(*((v58[10] as i64 + 8) as *mut u8) != 0x1) {
          break;
        }
      }
      if *((v58[6] as i64 + 8) as *mut u8) != 0x2 { // branch-flip
        v59 = *((v58[6] as i64 + 9) as *mut u64);
        v67 = *((v58[7] as i64 + 1) as *mut u64);
        v13._0_16_ = *((v58[7] as i64 + 8) as *mut [u8; 16]);
        v151 = SUB161(v13._0_16_,0xf);
        v150 = SUB167(v13._0_16_,8);
        v149 = SUB164(v13._0_16_,4);
        v145 = ((v59 as u64) >> 0x38) as u8;
        v144 = ((v59 as u64) >> 0x18) as u32;
        v143._1_3_ = v59 as [u8; 3];
        v148._1_3_ = SUB163(v13._0_16_,1);
        v148._0_1_ = ((v67 as u64) >> 0x38) as u8;
        v147 = ((v67 as u64) >> 0x30) as u8;
        v146 = v67 as [u8; 6];
        v13._0_16_ = *v22;
        v142 = SUB161(v13._0_16_,0xf);
        v141 = SUB166(v13._0_16_,9);
        v35 = SUB161(v13._0_16_,8);
        v140 = SUB161(v13._0_16_,7);
        v139 = SUB166(v13._0_16_,1);
        v23 = SUB161(v13._0_16_,0);
        v143 = CONCAT31(v143._1_3_,*((v58[6] as i64 + 8) as *mut u8));
        v153 = ((v22 as u64) >> 8) as [u8; 7];
        v152 = SUB81(v22,0);
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&mut v26,&mut v58[0xb],&mut v49[v64 * 0xb],&mut v23);
        if v89 == 0x2 {
          /* kuna: unstructured goto to label_105d7440c */ panic!("kuna: unstructured goto to label_105d7440c");
        }
        v59 = *((v95 + 8) as *mut u64);
        v3 = *((v95 + 0x10) as *mut u8);
        v26 = *((v95 + 0x11) as *mut i64);
        v87 = *((v95 + 0x19) as *mut u64) as [u8; 7];
        v13._0_16_ = *((v95 + 0x20) as *mut [u8; 16]);
        v92 = SUB167(v13._0_16_,9);
        v91 = SUB161(v13._0_16_,8);
        v90 = SUB166(v13._0_16_,2);
        v89 = SUB161(v13._0_16_,1);
        v88 = SUB161(v13._0_16_,0);
        v57 = *v61;
        v49 = v61[1] as *mut i64;
        v48 = *v49;
        *v49 = v48 + 1;
        if v57 != 0 { // branch-flip
          if v57 != 1 { // branch-flip
            if v48 < 0 {
              (*(SoftwareBreakpoint(1,0x105d75470) as *mut *const ()))(); // jump-as-call, return-dupe
              return;
            }
            v25 = 2;
          }
          else {
            if v48 < 0 {
              (*(SoftwareBreakpoint(1,0x105d75470) as *mut *const ()))();
              return;
            }
            v25 = 0;
          }
        }
        else {
          if v48 < 0 {
            (*(SoftwareBreakpoint(1,0x105d75470) as *mut *const ()))();
            return;
          }
          v25 = 1;
        }
        v57 = v61[2];
        v129 = ((v57 as u64) >> 0x28) as [u8; 3];
        v128 = ((v57 as u64) >> 8) as i32;
        v127 = v57 as u8;
        v126 = ((v49 as u64) >> 8) as [u8; 7];
        v39 = SUB81(v49,0);
        v125 = 0;
        if (v27[0] <= v75 || (v75 = v75 + 1, v27[0] <= v75)) {
          __RNvYINtNtCsaXgZSdqfaJg_8arrayvec8arrayvec8ArrayVecINtNtCs2EvyNBZUBuT_17delta_collections5btree15DivergenceEventINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB1Q_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB1Q_9file_tree9EntryPathEEKj40_ENtNtB7_13arrayvec_impl12ArrayVecImpl8truncateB1Q_(v27,0);
          v75 = 0;
          __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB1k_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB1k_9file_tree9EntryPathENtNtB7_9allocator12ArcAllocatorE7advanceB1k_(v24);
        }
        v140 = ((v59 as u64) >> 0x38) as u8;
        v139 = ((v59 as u64) >> 8) as [u8; 6];
        v23 = v59 as u8;
        v143._0_1_ = ((v26 as u64) >> 0x38) as u8;
        v142 = ((v26 as u64) >> 0x30) as u8;
        v141 = v26 as [u8; 6];
        v144 = ((v87 as [u8; 7]) >> 0x18) as u32;
        v143._1_3_ = v87 as [u8; 3];
        v147 = ((v90 as [u8; 6]) >> 0x28) as u8;
        v146 = (CONCAT62(v90,CONCAT11(v89,v88)) >> 8) as [u8; 6];
        v145 = v88;
        v149 = ((v92 as [u8; 7]) >> 0x18) as u32;
        v148 = CONCAT71(v92,v91) as u32;
        if v2 & 1 != 0 { // branch-flip
          v12._1_7_ = v125;
          v12[0] = v25;
          v12[8] = v39;
          v12._9_7_ = v126;
          v103 = SUB167(v12._0_16_,8);
          v105 = CONCAT35(v129,CONCAT41(v128,v127)) as [u8; 7];
          v50 = v29;
        }
        else {
          v13._1_7_ = v125;
          v13[0] = v25;
          v13[8] = v39;
          v13._9_7_ = v126;
          v103 = SUB167(v13._0_16_,8);
          v105 = CONCAT35(v129,CONCAT41(v128,v127)) as [u8; 7];
          v50 = v30;
        }
        v102 = v125;
        v31 = v25;
        v106 = ((v129 as [u8; 3]) >> 0x10) as u8;
        v104 = ((v126 as [u8; 7]) >> 0x30) as u8;
        v35 = v3;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBR_9file_tree9EntryPathINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v28,v50,&mut v23,&mut v31);
        if CONCAT71(v131,v28) != -1 {
          v57 = *(CONCAT71(v132,v36) as *mut i64);
          *(CONCAT71(v132,v36) as *mut i64) = v57 + -1;
          LORelease();
          if v57 != 1 {
            /* kuna: unstructured goto to label_105d74358 */ panic!("kuna: unstructured goto to label_105d74358");
          }
          DataMemoryBarrier(2,1);
          v54 = &mut v28;
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v54[8]); // crossjump-dupe
        }
      }
      else {
// label_105d7440c:
        v57 = *v61;
        v49 = v61[1] as *mut i64;
        v48 = *v49;
        *v49 = v48 + 1;
        if v57 != 2 { // branch-flip
          if v57 != 1 { // branch-flip
            if v48 < 0 {
              (*(SoftwareBreakpoint(1,0x105d75470) as *mut *const ()))();
              return;
            }
            v25 = 1;
          }
          else {
            if v48 < 0 {
              (*(SoftwareBreakpoint(1,0x105d75470) as *mut *const ()))();
              return;
            }
            v25 = 0;
          }
        }
        else {
          if v48 < 0 {
            (*(SoftwareBreakpoint(1,0x105d75470) as *mut *const ()))();
            return;
          }
          v25 = 2;
        }
        v57 = v61[2];
        v129 = ((v57 as u64) >> 0x28) as [u8; 3];
        v128 = ((v57 as u64) >> 8) as i32;
        v127 = v57 as u8;
        v126 = ((v49 as u64) >> 8) as [u8; 7];
        v39 = SUB81(v49,0);
        v125 = 0;
        if (v27[0] <= v75 || (v75 = v75 + 1, v27[0] <= v75)) {
          __RNvYINtNtCsaXgZSdqfaJg_8arrayvec8arrayvec8ArrayVecINtNtCs2EvyNBZUBuT_17delta_collections5btree15DivergenceEventINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB1Q_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB1Q_9file_tree9EntryPathEEKj40_ENtNtB7_13arrayvec_impl12ArrayVecImpl8truncateB1Q_(v27,0);
          v75 = 0;
          __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB1k_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB1k_9file_tree9EntryPathENtNtB7_9allocator12ArcAllocatorE7advanceB1k_(v24);
        }
        v57 = *(CONCAT71(v126,v39) as *mut i64);
        *(CONCAT71(v126,v39) as *mut i64) = v57 + -1;
        LORelease();
        if v57 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v54[8]);
        }
      }
// label_105d74358:
      if !(v75 < v27[0]) {
        break;
      }
    }
    v49 = v29._0_8_ as *mut i64;
    v57 = v79;
    v64 = v29._8_8_;
  }
  v20 = dat_10994f740;
  v69 = dat_10994f738;
  v67 = dat_10994f730;
  v59 = dat_10994f728;
  v34 = 0;
  v80 = 8;
  v81 = 0;
  v70 = SUB168(v9._0_16_,0);
  v71 = SUB168(v9._0_16_,8);
  v33 = v70;
  v82 = v71;
  v83 = v66;
  v84 = v62;
  v48 = *v49;
  v29._8_8_ = dat_10994f730;
  v29._0_8_ = dat_10994f728;
  v78 = dat_10994f738;
  v79 = dat_10994f740;
  if v57 != 0 {
    v60 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
    v61 = &mut v49[1];
    v56 = v49;
    loop {
      while v60 == 0 {
        v55 = &mut v61[1];
        v48 = *v61;
        v56 = &mut v56[-0x40];
        v60 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
        v61 = v55;
      }
      v63 = (v60 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v60 >> 7 & 0xff00ff00ff00ff) << 8;
      v63 = (v63 & 0xffff0000ffff0000) >> 0x10 | (v63 & 0xffff0000ffff) << 0x10;
      v60 = v60 - 1 & v60;
      v63 = LZCOUNT(v63 >> 0x20 | v63 << 0x20) & 0x78;
      v57 -= 1;
      v65 = v56[0xfffffffffffffff8 - v63];
      v68 = *(*(&mut v56[0xfffffffffffffffa - v63] as *mut [u8; 15]) as *mut u64);
      v18 = *(&mut v56[0xfffffffffffffffa - v63] as *mut [u8; 15]);
      v48 = v56[0xfffffffffffffffc - v63];
      v110 = ((v48 as u64) >> 0x38) as u8;
      v109 = v48 as [u8; 7];
      v106 = ((v68 as u64) >> 0x38) as u8;
      v105 = v68 as [u8; 7];
      v108 = ((v56[0xfffffffffffffffb - v63] as u64) >> 0x38) as u8;
      v107 = v56[0xfffffffffffffffb - v63] as [u8; 7];
      v102 = (v65 >> 8) as [u8; 7];
      v31 = v65 as u8;
      v104 = ((v56[0xfffffffffffffff9 - v63] as u64) >> 0x38) as u8;
      v103 = v56[0xfffffffffffffff9 - v63] as [u8; 7];
      v52 = v56[0xfffffffffffffffd - v63];
      v13._0_16_ = *(&mut v56[0xfffffffffffffffe - v63] as *mut [u8; 16]);
      v126 = SUB167(v13._0_16_,9);
      v39 = SUB161(v13._0_16_,8);
      v125 = SUB167(v13._0_16_,1);
      v25 = SUB161(v13._0_16_,0);
      if v52 == -1 {
        /* kuna: unstructured goto to label_105d752a4 */ panic!("kuna: unstructured goto to label_105d752a4");
      }
      v93 = v108;
      v92 = SUB157(v18,8);
      v91 = SUB151(v18,7);
      v90 = SUB156(v18,1);
      v89 = SUB151(v18,0);
      v131 = (v52 >> 8) as [u8; 7];
      v28 = v52 as u8;
      v135 = SUB163(v13._0_16_,0xd);
      v134 = SUB164(v13._0_16_,9);
      v26 = v65;
      v87 = v103;
      v88 = v104;
      v94 = v48;
      v36 = v25;
      v132 = v125;
      v133 = v39;
      __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_9file_tree9EntryPathINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBS_(&mut v32,v30,&mut v26);
      if v32 != -1 { // branch-flip
        if v32 != CONCAT71(v131,v28) {
// label_105d748cc:
          v142 = v104;
          v141 = ((v103 as [u8; 7]) >> 8) as [u8; 6];
          v35 = v103 as u8;
          v140 = ((v102 as [u8; 7]) >> 0x30) as u8;
          v139 = v102 as [u8; 6];
          v23 = v31;
          v147 = v108;
          v146 = ((v107 as [u8; 7]) >> 8) as [u8; 6];
          v145 = v107 as u8;
          v144 = (CONCAT17(v106,v105) >> 0x20) as u32;
          v143 = v105 as u32;
          v149 = (CONCAT17(v110,v109) >> 0x20) as u32;
          v148 = v109 as u32;
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v33,&mut v23);
          v63 = v81;
          v142 = ((v132 as [u8; 7]) >> 0x30) as u8;
          v141 = v132 as [u8; 6];
          v35 = v36;
          v140 = ((v131 as [u8; 7]) >> 0x30) as u8;
          v139 = v131 as [u8; 6];
          v23 = v28;
          v144 = (CONCAT35(v135,CONCAT41(v134,v133)) >> 0x20) as u32;
          v143 = CONCAT41(v134,v133) as u32;
          if v81 == v34 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4seal17SealedIntervalKeyNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v34);
          }
          v53 = (v80 + v63 * 0x78) as *mut u64;
          *v53 = 5;
          v53[1] = v32;
          v53[2] = v85 as u64;
          v53[3] = v86;
          v14._1_6_ = v139;
          v14[0] = v23;
          v14[7] = v140;
          v14[8] = v35;
          v14._9_6_ = v141;
          v14[0xf] = v142;
          *(&mut v53[4] as *mut [u8; 16]) = v14._0_16_;
          v53[6] = CONCAT44(v144,v143);
          /* kuna: unstructured goto to label_105d746cc */ panic!("kuna: unstructured goto to label_105d746cc");
        }
        v55 = CONCAT71(v132,v36) as *mut i64;
        v63 = CONCAT35(v135,CONCAT41(v134,v133));
        if (v85 != v55 && (v86 == v63)) {
          v1 = &mut v85[2];
          if memcmp(v1,&mut v55[2],v86) != 0 {
            /* kuna: unstructured goto to label_105d748cc */ panic!("kuna: unstructured goto to label_105d748cc");
          }
        }
        else if (v85 != v55 || (v86 != v63)) {
          /* kuna: unstructured goto to label_105d748cc */ panic!("kuna: unstructured goto to label_105d748cc");
        }
        v142 = ((v85 as u64) >> 0x38) as u8;
        v141 = ((v85 as u64) >> 8) as [u8; 6];
        v35 = v85 as u8;
        v140 = ((v32 as u64) >> 0x38) as u8;
        v139 = ((v32 as u64) >> 8) as [u8; 6];
        v23 = v32 as u8;
        v144 = (v86 >> 0x20) as u32;
        v143 = v86 as u32;
        v48 = *v85;
        *v85 = v48 + -1;
        LORelease();
        if v48 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v35);
        }
        v48 = *(CONCAT71(v132,v36) as *mut i64);
        *(CONCAT71(v132,v36) as *mut i64) = v48 + -1;
        LORelease();
        if v48 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v36);
        }
      }
      else {
        v142 = v104;
        v141 = ((v103 as [u8; 7]) >> 8) as [u8; 6];
        v35 = v103 as u8;
        v140 = ((v102 as [u8; 7]) >> 0x30) as u8;
        v139 = v102 as [u8; 6];
        v23 = v31;
        v147 = v108;
        v146 = ((v107 as [u8; 7]) >> 8) as [u8; 6];
        v145 = v107 as u8;
        v144 = (CONCAT17(v106,v105) >> 0x20) as u32;
        v143 = v105 as u32;
        v149 = (CONCAT17(v110,v109) >> 0x20) as u32;
        v148 = v109 as u32;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v33,&mut v23);
        v63 = v81;
        v142 = ((v132 as [u8; 7]) >> 0x30) as u8;
        v141 = v132 as [u8; 6];
        v35 = v36;
        v140 = ((v131 as [u8; 7]) >> 0x30) as u8;
        v139 = v131 as [u8; 6];
        v23 = v28;
        v144 = (CONCAT35(v135,CONCAT41(v134,v133)) >> 0x20) as u32;
        v143 = CONCAT41(v134,v133) as u32;
        if v81 == v34 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4seal17SealedIntervalKeyNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v34);
        }
        v53 = (v80 + v63 * 0x78) as *mut u64;
        *v53 = 3;
        v15._1_6_ = v139;
        v15[0] = v23;
        v15[7] = v140;
        v15[8] = v35;
        v15._9_6_ = v141;
        v15[0xf] = v142;
        *(&mut v53[1] as *mut [u8; 16]) = v15._0_16_;
        v53[3] = CONCAT44(v144,v143);
// label_105d746cc:
        v81 = v63 + 1;
      }
      if !(v57 != 0) {
        break;
      }
    }
  }
// label_105d74924:
  if v64 != 0 {
    _quirks_memset_memset(v49,0xff,v64 + 9);
  }
  v57 = v77;
  v13._0_16_ = v30._0_16_;
  v78 = v64;
  if 8 <= v64 {
    v78 = (v64 + 1 >> 3) * 7;
  }
  v29._8_8_ = v64;
  v29._0_8_ = v49 as u64;
  v79 = 0;
  v68 = v30._0_8_;
  v21 = v30._8_8_;
  v48 = *(v30._0_8_ as *mut i64);
  v30._8_8_ = v67;
  v30._0_8_ = v59;
  v76 = v69;
  v77 = v20;
  if v57 != 0 {
    v64 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
    v49 = (v68 + 8) as *mut i64;
    v61 = v68 as *mut i64;
    loop {
      while v64 == 0 {
        v56 = &mut v49[1];
        v48 = *v49;
        v61 = &mut v61[-0x40];
        v64 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
        v49 = v56;
      }
      v60 = (v64 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v64 >> 7 & 0xff00ff00ff00ff) << 8;
      v60 = (v60 & 0xffff0000ffff0000) >> 0x10 | (v60 & 0xffff0000ffff) << 0x10;
      v64 = v64 - 1 & v64;
      v60 = LZCOUNT(v60 >> 0x20 | v60 << 0x20) & 0x78;
      v57 -= 1;
      v26 = *(*(&mut v61[0xfffffffffffffff8 - v60] as *mut [u8; 15]) as *mut i64);
      v18 = *(&mut v61[0xfffffffffffffff8 - v60] as *mut [u8; 15]);
      v59 = *(*(&mut v61[0xfffffffffffffffa - v60] as *mut [u8; 15]) as *mut u64);
      v19 = *(&mut v61[0xfffffffffffffffa - v60] as *mut [u8; 15]);
      v94 = v61[0xfffffffffffffffc - v60];
      v88 = ((v61[0xfffffffffffffff9 - v60] as u64) >> 0x38) as u8;
      v87 = v61[0xfffffffffffffff9 - v60] as [u8; 7];
      v91 = ((v59 as u64) >> 0x38) as u8;
      v90 = ((v59 as u64) >> 8) as [u8; 6];
      v89 = v59 as u8;
      v93 = ((v61[0xfffffffffffffffb - v60] as u64) >> 0x38) as u8;
      v92 = v61[0xfffffffffffffffb - v60] as [u8; 7];
      v48 = v61[0xfffffffffffffffd - v60];
      v12._0_16_ = *(&mut v61[0xfffffffffffffffe - v60] as *mut [u8; 16]);
      v104 = SUB161(v12._0_16_,0xf);
      v103 = SUB167(v12._0_16_,8);
      v102 = SUB167(v12._0_16_,1);
      v31 = SUB161(v12._0_16_,0);
      if v48 == -1 {
        /* kuna: unstructured goto to label_105d7532c */ panic!("kuna: unstructured goto to label_105d7532c");
      }
      v142 = v88;
      v141 = SUB156(v18,9);
      v35 = SUB151(v18,8);
      v140 = SUB151(v18,7);
      v139 = SUB156(v18,1);
      v23 = SUB151(v18,0);
      v147 = v93;
      v146 = SUB156(v19,9);
      v145 = SUB151(v19,8);
      v144 = SUB154(v19,4);
      v143 = SUB154(v19,0);
      v149 = ((v94 as u64) >> 0x20) as u32;
      v148 = v94 as u32;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v33,&mut v23);
      v60 = v81;
      if v81 == v34 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4seal17SealedIntervalKeyNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v34);
      }
      v53 = (v80 + v60 * 0x78) as *mut u64;
      *v53 = 4;
      v53[1] = v48;
      v8._1_7_ = v102;
      v8[0] = v31;
      v8._8_7_ = v103;
      v8[0xf] = v104;
      *(&mut v53[2] as *mut [u8; 16]) = v8._0_16_;
      v81 = v60 + 1;
      if !(v57 != 0) {
        break;
      }
    }
  }
// label_105d74a78:
  if v21 != 0 {
    _quirks_memset_memset(v68,0xff,v21 + 9);
  }
  v76 = v21;
  if 8 <= (v21 as u64) {
    v76 = (v21 + 1 >> 3) * 7;
  }
  v77 = 0;
  v157 = *((a1 as i64 + 0x138) as *mut i64) + 0x10;
  v166 = *((a2 as i64 + 0x138) as *mut i64) + 0x10;
  v147 = ((v166 as u64) >> 0x38) as u8;
  v146 = ((v166 as u64) >> 8) as [u8; 6];
  v145 = v166 as u8;
  v169 = 0;
  v172 = 0;
  v144 = ((v157 as u64) >> 0x20) as u32;
  v143 = v157 as u32;
  v140 = 0;
  v139 = 0;
  v23 = 0;
  v173 = 0;
  v152 = 2;
  v158 = 0;
  v148 = 1;
  v165 = 2;
  v167 = 0;
  v164 = 1;
  v30._0_16_ = v13._0_16_;
  __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB1k_7history12WorktreeFileEINtNtCs8Mbv00yxnRz_4core6option6OptionNtB1i_7InodeIdENtNtB7_9allocator12ArcAllocatorE7advanceB1k_(&mut v23);
  v49 = memcpy(&mut v26,&mut v23,0x1f48);
  v38._0_16_ = v9._0_16_;
  v98 = v66;
  v99 = v62;
  v37._0_16_ = v9._0_16_;
  v100 = v66;
  v101 = v62;
  v64 = v96 as u64;
  if v64 <= v97 { // branch-flip
    v47 = 1;
    v62 = v51;
  }
  else {
    v53 = (&mut v31 as u64 | 1) as *mut u64;
    loop {
      v62 = *(&mut v46[v97 * 0x60 + -8] as *mut i64);
      v4 = v46[v97 * 0x60];
      if (v64 <= v97 || (v97 = v97 + 1, v64 <= v97)) {
        if v64 != 0 {
          v96 = 0;
        }
        v97 = 0;
        __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB1k_7history12WorktreeFileEINtNtCs8Mbv00yxnRz_4core6option6OptionNtB1i_7InodeIdENtNtB7_9allocator12ArcAllocatorE7advanceB1k_(&mut v26);
      }
      v54 = (v62 + 0x70) as *mut u8;
      v2 = *v54;
      v5 = v2 as u32 - 2;
      if v2 <= 1 {
        v5 = 1;
      }
      if v5 != 0 {
        if v5 & 0xff != 1 { // branch-flip
          v54 = (v62 + 0x78) as *mut u8;
          if *v54 & 1 != 0 {
            /* kuna: unstructured goto to label_105d74c08 */ panic!("kuna: unstructured goto to label_105d74c08");
          }
          v57 = 0x78;
// label_105d74c60:
          v31 = 0;
          v57 = v62 + v57;
          v66 = *((v57 + 1) as *mut u64);
          v59 = *((v57 + 9) as *mut u64);
          v140 = ((v66 as u64) >> 0x38) as u8;
          v139 = ((v66 as u64) >> 8) as [u8; 6];
          v23 = v66 as u8;
          v142 = ((v59 as u64) >> 0x38) as u8;
          v141 = ((v59 as u64) >> 8) as [u8; 6];
          v35 = v59 as u8;
          v143 = *((v57 + 0x11) as *mut u32);
        }
        else {
          if v2 & 1 == 0 {
            v57 = 0x70;
            /* kuna: unstructured goto to label_105d74c60 */ panic!("kuna: unstructured goto to label_105d74c60");
          }
// label_105d74c08:
          v64 = *(&mut v54[0x10] as *mut u64);
          v7 = *(&mut v54[8] as *mut *mut u8);
          if *(&mut v54[0x28] as *mut u64) <= 1 {
            v64 = *(&mut v54[0x28] as *mut u64);
            v7 = &mut v54[8];
          }
          v110 = 0;
          v109 = 0;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&mut v31,v7,&mut v7[v64 * 0x20]);
          v16._0_8_ = CONCAT17(v110,v109);
          v141 = ((v102 as [u8; 7]) >> 8) as [u8; 6];
          v35 = v102 as u8;
          v140 = v31;
          v144._0_3_ = (CONCAT17(v104,v103) >> 0x28) as [u8; 3];
          v143 = ((v103 as [u8; 7]) >> 8) as u32;
          v142 = v103 as u8;
          v146 = (CONCAT17(v106,v105) >> 0x10) as [u8; 6];
          v145 = ((v105 as [u8; 7]) >> 8) as u8;
          v144._3_1_ = v105 as u8;
          v149._0_3_ = (CONCAT17(v108,v107) >> 0x28) as [u8; 3];
          v148 = ((v107 as [u8; 7]) >> 8) as u32;
          v147 = v107 as u8;
          v150 = (CONCAT17(v110,v109) >> 8) as [u8; 7];
          v149._3_1_ = v109 as u8;
          v31 = 1;
        }
        *v53 = CONCAT17(v140,CONCAT61(v139,v23));
        v53[1] = CONCAT17(v142,CONCAT61(v141,v35));
        v53[2] = CONCAT44(v144,v143);
        v53[3] = CONCAT17(v147,CONCAT61(v146,v145));
        *((v53 as i64 + 0x1f) as *mut u64) = CONCAT35(v149 as [u8; 3],CONCAT41(v148,v147));
        *((v53 as i64 + 0x27) as *mut u64) = CONCAT71(v150,v149._3_1_);
        if v4 != b'\0' { // branch-flip
          v9._0_16_ = *((v62 + 0x418) as *mut [u8; 16]);
          v13._0_16_ = *((v62 + 0x428) as *mut [u8; 16]);
          v132 = SUB167(v9._0_16_,9);
          v36 = SUB161(v9._0_16_,8);
          v131 = SUB167(v9._0_16_,1);
          v28 = SUB161(v9._0_16_,0);
          v136 = SUB168(v13._0_16_,8);
          v135 = SUB163(v13._0_16_,5);
          v134 = SUB164(v13._0_16_,1);
          v133 = SUB161(v13._0_16_,0);
          v16._0_8_ = *((v62 + 0x438) as *mut u64);
          v50 = v37;
        }
        else {
          v9._0_16_ = *((v62 + 0x418) as *mut [u8; 16]);
          v13._0_16_ = *((v62 + 0x428) as *mut [u8; 16]);
          v132 = SUB167(v9._0_16_,9);
          v36 = SUB161(v9._0_16_,8);
          v131 = SUB167(v9._0_16_,1);
          v28 = SUB161(v9._0_16_,0);
          v136 = SUB168(v13._0_16_,8);
          v135 = SUB163(v13._0_16_,5);
          v134 = SUB164(v13._0_16_,1);
          v133 = SUB161(v13._0_16_,0);
          v16._0_8_ = *((v62 + 0x438) as *mut u64);
          v50 = v38;
        }
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtNtBR_10repository3dag21RepositoryFileVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v23,v50,&mut v28,&mut v31);
        if (v23 == 1 && (2 <= CONCAT17(v151,v150))) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v142,CONCAT61(v141,v35)),CONCAT17(v151,v150) << 5,8);
        }
      }
      v64 = v96 as u64;
      if !(v97 < v64) {
        break;
      }
    }
    v47 = v37._8_8_ == 0;
    v49 = core::ptr::null_mut__;
    v62 = 0;
    if v37._8_8_ != 0 {
      v49 = (v37._0_8_ + (v37._8_8_ * -0xb + -0xb) * 8) as *mut i64;
      v62 = v37._8_8_ * 0x59 + 0x61;
    }
    if v101 != 0 {
      v57 = *(v37._0_8_ as *mut i64);
      v61 = (v37._0_8_ + 8) as *mut i64;
      v64 = CONCAT17(-(0 <= v57),CONCAT16(-(b'\0' <= (((v57 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v57 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v57 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v57 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v57 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v57 as u64) >> 8) as u8)),-(b'\0' <= (v57 as u8))))))))) & 0x8080808080808080;
      v56 = v37._0_8_ as *mut i64;
      v57 = v101;
      loop {
        while v64 == 0 {
          v55 = &mut v61[1];
          v48 = *v61;
          v56 = &mut v56[-0x58];
          v64 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
          v61 = v55;
        }
        v60 = (v64 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v64 >> 7 & 0xff00ff00ff00ff) << 8;
        v60 = (v60 & 0xffff0000ffff0000) >> 0x10 | (v60 & 0xffff0000ffff) << 0x10;
        v64 = v64 - 1 & v64;
        v6 = ((LZCOUNT(v60 >> 0x20 | v60 << 0x20) as u64) >> 3) as i32;
        v57 -= 1;
        v66 = *((v56 as i64 + -v6 as i64 * 0x58 + -0x2f) as *mut u64);
        v59 = *((v56 as i64 + -v6 as i64 * 0x58 + -0x27) as *mut u64);
        v67 = *((v56 as i64 + -v6 as i64 * 0x58 + -0x1f) as *mut u64);
        v69 = *((v56 as i64 + -v6 as i64 * 0x58 + -0x17) as *mut u64);
        v13._0_16_ = *((v56 as i64 + -v6 as i64 * 0x58 + -0x3f) as *mut [u8; 16]);
        v117._0_15_ = SUB1615(*(&mut v56[-v6 as i64 * 0xb + -2] as *mut [u8; 16]),1);
        v110 = ((v66 as u64) >> 0x38) as u8;
        v109 = v66 as [u8; 7];
        v112 = ((v59 as u64) >> 0x38) as u8;
        v111 = v59 as [u8; 7];
        v114 = ((v67 as u64) >> 0x38) as u8;
        v113 = v67 as [u8; 7];
        v116 = ((v69 as u64) >> 0x38) as u8;
        v115 = v69 as [u8; 7];
        v108 = SUB161(v13._0_16_,0xf);
        v107 = SUB167(v13._0_16_,8);
        v106 = SUB161(v13._0_16_,7);
        v105 = SUB167(v13._0_16_,0);
        v9._0_16_ = *((v56 as i64 + -v6 as i64 * 0x58 + -0x4f) as *mut [u8; 16]);
        v104 = SUB161(v9._0_16_,0xf);
        v103 = SUB167(v9._0_16_,8);
        v102 = SUB167(v9._0_16_,1);
        v31 = SUB161(v9._0_16_,0);
        if *(&mut v56[-v6 as i64 * 0xb + -10] as *mut u8) == 2 {
          /* kuna: unstructured goto to label_105d753a4 */ panic!("kuna: unstructured goto to label_105d753a4");
        }
        v120 = SUB161(v9._0_16_,7);
        v119 = SUB167(v9._0_16_,0);
        v124 = SUB168(v13._0_16_,7);
        v123 = v105;
        v122 = v104;
        v9._1_7_ = v113;
        v9[0] = v112;
        v9[8] = v114;
        v9._9_7_ = v115;
        v125 = v109;
        v25 = v108;
        v126 = v111;
        v39 = v110;
        v130 = SUB168(v9._0_16_,8);
        v129 = ((v67 as u64) >> 0x20) as [u8; 3];
        v128 = v67 as i32;
        v127 = v112;
        v10._1_15_ = v117._0_15_;
        v10[0] = v116;
        v43 = v56[-v6 as i64 * 0xb + -0xb];
        v118 = *(&mut v56[-v6 as i64 * 0xb + -10] as *mut u8);
        v121 = v103;
        if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&mut v33,&mut v43) & 1 != 0 { // branch-flip
// label_105d75074:
          if (v25 != 0 && (2 <= (v10._8_8_ as u64))) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v126,v39),v10._8_8_ << 5,8);
          }
        }
        else {
          __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtNtBS_10repository3dag21RepositoryFileVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBS_(&mut v23,v38,&mut v43);
          v2 = v23;
          if v23 == 2 {
            /* kuna: unstructured goto to label_105d75074 */ panic!("kuna: unstructured goto to label_105d75074");
          }
          v136 = CONCAT17(v147,CONCAT61(v146,v145));
          v131 = (CONCAT17(v140,CONCAT61(v139,v23)) >> 8) as [u8; 7];
          v28 = v23;
          v132 = (CONCAT17(v142,CONCAT61(v141,v35)) >> 8) as [u8; 7];
          v36 = v35;
          v135 = ((v144 as u32) >> 8) as [u8; 3];
          v134 = (CONCAT44(v144,v143) >> 8) as i32;
          v133 = v143 as u8;
          v16._4_4_ = v149;
          v16._0_4_ = v148;
          v16._8_7_ = v150;
          v16[0xf] = v151;
          if v23 == v25 {
            if v23 & 1 == 0 {
              if (CONCAT17(v35,v131) == CONCAT17(v39,v125) && CONCAT17(v133,v132) == CONCAT17(v127,v126)) && v134 == v128 {
                /* kuna: unstructured goto to label_105d75074 */ panic!("kuna: unstructured goto to label_105d75074");
              }
              /* kuna: unstructured goto to label_105d751c4 */ panic!("kuna: unstructured goto to label_105d751c4");
            }
            v60 = CONCAT35(v135,CONCAT41(v134,v133));
            v54 = CONCAT71(v132,v35) as *mut u8;
            if (v16._8_8_ as u64) <= 1 {
              v60 = v16._8_8_;
              v54 = &mut v36;
            }
            v63 = CONCAT35(v129,CONCAT41(v128,v127));
            v50 = CONCAT71(v126,v39) as *mut u8;
            if (v10._8_8_ as u64) <= 1 {
              v63 = v10._8_8_;
              v50 = &mut v39;
            }
            if v60 != v63 {
              /* kuna: unstructured goto to label_105d751c4 */ panic!("kuna: unstructured goto to label_105d751c4");
            }
            if v60 != 0 {
              v48 = 0;
              loop {
                if (*(&mut v54[v48] as *mut i64) != *(&mut v50[v48] as *mut i64) || (v54[v48 + 8] != v50[v48 + 8])) {
                  /* kuna: unstructured goto to label_105d751c4 */ panic!("kuna: unstructured goto to label_105d751c4");
                }
                if v54[v48 + 8] != 0 { // branch-flip
                  if *(&mut v54[v48 + 0x11] as *mut i64) != *(&mut v50[v48 + 0x11] as *mut i64) || *(&mut v54[v48 + 9] as *mut i64) != *(&mut v50[v48 + 9] as *mut i64) {
                    /* kuna: unstructured goto to label_105d751c4 */ panic!("kuna: unstructured goto to label_105d751c4");
                  }
                }
                else if (*(&mut v54[v48 + 9] as *mut i64) != *(&mut v50[v48 + 9] as *mut i64) || *(&mut v54[v48 + 0x11] as *mut i64) != *(&mut v50[v48 + 0x11] as *mut i64)) || *(&mut v54[v48 + 0x19] as *mut i32) != *(&mut v50[v48 + 0x19] as *mut i32) {
                  /* kuna: unstructured goto to label_105d751c4 */ panic!("kuna: unstructured goto to label_105d751c4");
                }
                v48 += 0x20;
                v60 -= 1;
                if !(v60 != 0) {
                  break;
                }
              }
              /* kuna: unstructured goto to label_105d7527c */ panic!("kuna: unstructured goto to label_105d7527c");
            }
// label_105d75280:
            if 2 <= (v16._8_8_ as u64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v132,v36),v16._8_8_ << 5,8);
            }
            /* kuna: unstructured goto to label_105d75074 */ panic!("kuna: unstructured goto to label_105d75074");
          }
// label_105d751c4:
          v142 = ((v119 as [u8; 7]) >> 0x30) as u8;
          v141 = v119 as [u8; 6];
          v35 = v118;
          v140 = ((v43 as u64) >> 0x38) as u8;
          v139 = ((v43 as u64) >> 8) as [u8; 6];
          v23 = v43 as u8;
          v147 = ((v123 as [u8; 7]) >> 0x30) as u8;
          v146 = v123 as [u8; 6];
          v145 = v122;
          v144 = ((v121 as [u8; 7]) >> 0x18) as u32;
          v143 = CONCAT71(v121,v120) as u32;
          v149 = ((v124 as u64) >> 0x20) as u32;
          v148 = v124 as u32;
          __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17derive_inode_pathB7_(&mut v44,a1 as i64 + 0x110,&mut v23);
          v60 = v81;
          if v44 == -1 {
// label_105d7527c:
            if v2 == 0 {
              /* kuna: unstructured goto to label_105d75074 */ panic!("kuna: unstructured goto to label_105d75074");
            }
            /* kuna: unstructured goto to label_105d75280 */ panic!("kuna: unstructured goto to label_105d75280");
          }
          v140 = ((v44 as u64) >> 0x38) as u8;
          v139 = ((v44 as u64) >> 8) as [u8; 6];
          v23 = v44 as u8;
          v142 = ((v137 as u64) >> 0x38) as u8;
          v141 = ((v137 as u64) >> 8) as [u8; 6];
          v35 = v137 as u8;
          v147 = ((v131 as [u8; 7]) >> 0x30) as u8;
          v146 = v131 as [u8; 6];
          v145 = v28;
          v149 = ((v132 as [u8; 7]) >> 0x18) as u32;
          v148 = CONCAT71(v132,v36) as u32;
          v144 = ((v138 as u64) >> 0x20) as u32;
          v143 = v138 as u32;
          v153 = ((v136 as u64) >> 8) as [u8; 7];
          v152 = v136 as u8;
          v151 = ((v135 as [u8; 3]) >> 0x10) as u8;
          v150 = CONCAT35(v135,CONCAT41(v134,v133)) as [u8; 7];
          v154 = v16._0_8_;
          v155 = v16._8_8_;
          v156 = CONCAT71(v109,v108);
          v157 = CONCAT71(v111,v110);
          v158 = CONCAT71(v113,v112);
          v159 = CONCAT71(v115,v114);
          v11._1_15_ = v117._0_15_;
          v11[0] = v116;
          if v81 == v34 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4seal17SealedIntervalKeyNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v34);
          }
          v53 = (v80 + v60 * 0x78) as *mut u64;
          *v53 = CONCAT17(v140,CONCAT61(v139,v23));
          v53[1] = CONCAT17(v142,CONCAT61(v141,v35));
          v53[8] = v155;
          v53[9] = v156;
          v53[10] = v157;
          v53[0xb] = v158;
          v53[0xc] = v159;
          v53[0xd] = v11._0_8_;
          v53[0xe] = v11._8_8_;
          v53[2] = CONCAT44(v144,v143);
          v53[3] = CONCAT17(v147,CONCAT61(v146,v145));
          v53[4] = CONCAT44(v149,v148);
          v53[5] = CONCAT17(v151,v150);
          v17._1_7_ = v153;
          v17[0] = v152;
          v17._8_8_ = v154;
          *(&mut v53[6] as *mut [u8; 16]) = v17._0_16_;
          v81 = v60 + 1;
        }
        if !(v57 != 0) {
          break;
        }
      }
    }
  }
// label_105d74dc4:
  if (!v47 && (v62 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49);
  }
  v62 = v80;
  v140 = ((v40 as u64) >> 0x38) as u8;
  v139 = ((v40 as u64) >> 8) as [u8; 6];
  v23 = v40 as u8;
  if 2 <= v81 {
    if 0x15 <= v81 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb8worktree14WorktreeChangeNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_7sort_byNCNvMsa_B11_INtNtB13_7history16WorktreeSnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB2N_12WorktreeFileE13changes_since0E0INtNtB1W_3vec3VecBZ_EEB13_(v80,v81,&mut v23);
    }
    else {
      v57 = v81 * 0x78 + -0x78;
      v48 = v80;
      loop {
        v48 += 0x78;
        __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort11insert_tailNtNtCs3D23YHuNlAj_7deltadb8worktree14WorktreeChangeNCINvMNtCshxvaOLs88l5_5alloc5sliceSB18_7sort_byNCNvMsa_B1a_INtNtB1c_7history16WorktreeSnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB2X_12WorktreeFileE13changes_since0E0EB1c_(v62,v48);
        v57 -= 0x78;
        if !(v57 != 0) {
          break;
        }
      }
    }
  }
  *a0 = v80;
  a0[1] = v80;
  a0[2] = v34;
  a0[3] = v80 + v81 * 0x78;
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtNtBT_10repository3dag21RepositoryFileVersionEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v38);
  if (v82 != 0 && (v62 = v82 * 0x29 + 0x31, v62 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33 + v82 * -0x28 + -0x28,v62,8);
  }
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v29);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v30);
  v64 = v72 as u64;
  if v72 != 0 {
    v72 = 0;
    v53 = v41;
    loop {
      if v53[-1] != -1 {
        v62 = *(*v53 as *mut i64);
        *(*v53 as *mut i64) = v62 + -1;
        LORelease();
        if v62 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v53);
        }
      }
      v53 = &mut v53[5];
      v64 -= 1;
      if !(v64 != 0) {
        break;
      }
    }
  }
  v64 = v73 as u64;
  if v73 != 0 {
    v73 = 0;
    v53 = v42;
    loop {
      if v53[-1] != -1 {
        v62 = *(*v53 as *mut i64);
        *(*v53 as *mut i64) = v62 + -1;
        LORelease();
        if v62 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v53);
        }
      }
      v53 = &mut v53[5];
      v64 -= 1;
      if !(v64 != 0) {
        break;
      }
    }
  }
  __RNvYINtNtCsaXgZSdqfaJg_8arrayvec8arrayvec8ArrayVecINtNtCs2EvyNBZUBuT_17delta_collections5btree15DivergenceEventINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB1Q_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB1Q_9file_tree9EntryPathEEKj40_ENtNtB7_13arrayvec_impl12ArrayVecImpl8truncateB1Q_(v27,0);
  return;
// label_105d752a4:
  while v57 != 0 {
    while v60 == 0 {
      v55 = &mut v61[1];
      v48 = *v61;
      v56 = &mut v56[-0x40];
      v60 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
      v61 = v55;
    }
    v63 = (v60 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v60 >> 7 & 0xff00ff00ff00ff) << 8;
    v63 = (v63 & 0xffff0000ffff0000) >> 0x10 | (v63 & 0xffff0000ffff) << 0x10;
    v55 = v56[0xfffffffffffffffe - (LZCOUNT(v63 >> 0x20 | v63 << 0x20) & 0x78)] as *mut i64;
    v48 = *v55;
    *v55 = v48 + -1;
    LORelease();
    if v48 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v56[0xfffffffffffffffe - (LZCOUNT(v63 >> 0x20 | v63 << 0x20) & 0x78)]);
    }
    v60 = v60 - 1 & v60;
    v57 -= 1;
  }
  /* kuna: unstructured goto to label_105d74924 */ panic!("kuna: unstructured goto to label_105d74924");
// label_105d7532c:
  while v57 != 0 {
    while v64 == 0 {
      v56 = &mut v49[1];
      v48 = *v49;
      v61 = &mut v61[-0x40];
      v64 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
      v49 = v56;
    }
    v60 = (v64 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v64 >> 7 & 0xff00ff00ff00ff) << 8;
    v60 = (v60 & 0xffff0000ffff0000) >> 0x10 | (v60 & 0xffff0000ffff) << 0x10;
    v56 = v61[0xfffffffffffffffe - (LZCOUNT(v60 >> 0x20 | v60 << 0x20) & 0x78)] as *mut i64;
    v48 = *v56;
    *v56 = v48 + -1;
    LORelease();
    if v48 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v61[0xfffffffffffffffe - (LZCOUNT(v60 >> 0x20 | v60 << 0x20) & 0x78)]);
    }
    v64 = v64 - 1 & v64;
    v57 -= 1;
  }
  /* kuna: unstructured goto to label_105d74a78 */ panic!("kuna: unstructured goto to label_105d74a78");
// label_105d753a4:
  while v57 != 0 {
    while v64 == 0 {
      v55 = &mut v61[1];
      v48 = *v61;
      v56 = &mut v56[-0x58];
      v64 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
      v61 = v55;
    }
    v60 = (v64 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v64 >> 7 & 0xff00ff00ff00ff) << 8;
    v60 = (v60 & 0xffff0000ffff0000) >> 0x10 | (v60 & 0xffff0000ffff) << 0x10;
    v6 = ((LZCOUNT(v60 >> 0x20 | v60 << 0x20) as u64) >> 3) as i32;
    if (*(&mut v56[-v6 as i64 * 0xb + -6] as *mut u8) != b'\0' && (2 <= (v56[-v6 as i64 * 0xb + -1] as u64))) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56[-v6 as i64 * 0xb + -5],v56[-v6 as i64 * 0xb + -1] << 5,8);
    }
    v64 = v64 - 1 & v64;
    v57 -= 1;
  }
  /* kuna: unstructured goto to label_105d74dc4 */ panic!("kuna: unstructured goto to label_105d74dc4");
}