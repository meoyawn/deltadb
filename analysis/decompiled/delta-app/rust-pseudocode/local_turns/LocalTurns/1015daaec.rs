// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <local_turns::LocalTurns>::new
// Address: 0x1015daaec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns3new(mut a0: *mut struct_85, mut a1: *mut (), mut a2: *mut u64, mut a3: u64, mut a4: *mut (), mut a5: u64, mut a6: u64, mut a7: u64, mut a8: *mut struct_16, mut a9: *mut u64, mut a10: *mut [u8; 16], mut a11: u64, mut a12: u64, mut a13: u64, mut a14: u64, mut a15: *mut [u8; 16], mut a16: *mut [u8; 16], mut a17: u64, mut a18: *mut u64)
{
  let mut v1: *mut i64; // x10
  let mut v2: u32; // stack - 0x40cc | w9
  let mut v3: u32; // stack - 0x40d0 | w8
  let mut v4: u8; // stack - 0x40f4 | w8
  let mut v5: [u8; 16]; // q3 | stack - 0x16a8 | stack - 0x16b0
  let mut v6: [u8; 16]; // q2 | stack - 0x1698 | stack - 0x16a0
  let mut v7: [u8; 16]; // q1 | q3 | ram 0x1095a4c48 | stack - 0x1641 | stack - 0x1678 | stack - 0x1680 | x1:x0
  let mut v8: [u8; 16]; // q2 | stack - 0x1651 | stack - 0x1658 | stack - 0x1660
  let mut v9: [u8; 16]; // q0 | stack - 0x1641 | stack - 0x1648 | stack - 0x1649 | stack - 0x1650
  let mut v10: [u8; 16]; // stack - 0x16c8
  let mut v11: [u8; 16]; // stack - 0x16c8
  let mut v12: *mut u64; // stack + 0x0 | x24
  let mut v13: *mut [u8; 16]; // stack + 0x8 | x25
  let mut v14: u64; // stack + 0x10 | x23
  let mut v15: u64; // stack + 0x18 | x19
  let mut v16: u64; // stack + 0x20 | x20
  let mut v17: u64; // stack + 0x28 | stack - 0x4118 | x8
  let mut v18: *mut u64; // stack + 0x48 | stack - 0x40c8 | x19 | x20 | x8
  let mut v19: [u8; 16]; // q0 | stack - 0x40c0
  let mut v20: [u8; 16]; // d0 | q0 | q1 | q2 | stack - 0x16d0 | stack - 0x40c0
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x2ba0
  let mut v22: *mut i64; // d0 | stack - 0x1758 | x0 | x22 | x26 | x8
  let mut v23: [u8; 4032]; // stack - 0x4020
  let mut v24: u64; // q1 | stack - 0x2b88
  let mut v25: u64; // d0 | stack - 0x2bb0
  let mut v26: *mut u64; // stack - 0x4028 | x0 | x22 | x23 | x8
  let mut v27: [u8; 32]; // stack - 0x16f0
  let mut v28: u64; // d1 | stack - 0xa8
  let mut v29: [u8; 16]; // d1 | q0 | q1 | ram 0x107d9c440 | stack - 0x1750 | x0
  let mut v30: *mut [u8; 16]; // stack - 0x88 | x0 | x24
  let mut v31: [u8; 16]; // q0 | stack - 0x1770
  let mut v32: *mut u64; // x0 | x21
  let mut v33: *mut u64; // stack - 0x4028 | x0 | x22 | x23 | x8
  let mut v34: *mut (); // x0 | x25
  let mut v35: *mut struct_86; // x0
  let mut v36: *mut [u8; 16]; // stack + 0x30 | stack - 0x4120 | x0 | x24 | x8
  let mut v37: *mut u64; // x0 | x25
  let mut v38: *mut struct_12; // x0 | x26 | x8
  let mut v39: *mut [u8; 16]; // stack + 0x38 | stack - 0x4110 | x0 | x20 | x26 | x8
  let mut v40: *mut i64; // x1
  let mut v41: i64; // x1
  let mut v42: i64; // tmp_ldxn | x0 | x8
  let mut v43: *mut *const (); // pc | x9
  let mut v44: *mut i64; // stack - 0x1758 | x0 | x22 | x26
  let mut v45: u64; // stack - 0x4108 | x20 | x28 | x9
  let mut v46: [u8; 16]; // d0 | q0
  let mut v47: [u8; 16]; // d0 | q0
  let mut v48: u64; // d0 | q0
  let mut v49: u64; // d1 | q0
  let mut v50: u64; // q0
  let mut v51: u64; // q1
  let mut v52: [u8; 16]; // q1 | stack - 0x40b0
  let mut v53: u64; // d0 | stack - 0x40a0
  let mut v54: u64; // q0 | stack - 0x4098
  let mut v55: u64; // d1 | stack - 0x4090
  let mut v56: u64; // q1 | stack - 0x4088
  let mut v57: u64; // d0 | stack - 0x4080
  let mut v58: u64; // q0 | stack - 0x4078
  let mut v59: u64; // d1 | stack - 0x4070
  let mut v60: u64; // q1 | stack - 0x4068
  let mut v61: u64; // d0 | stack - 0x4060
  let mut v62: u64; // q0 | stack - 0x4058
  let mut v63: u64; // d1 | stack - 0x4050
  let mut v64: u64; // q1 | stack - 0x1658 | stack - 0x4048
  let mut v65: u64; // d0 | stack - 0x1650 | stack - 0x4040
  let mut v66: u64; // q0 | stack - 0x1648 | stack - 0x4038
  let mut v67: u64; // stack - 0x4030 | x8
  let mut v68: u64; // stack - 0x3060
  let mut v69: u64; // d0 | stack - 0x2c00
  let mut v70: u64; // q0 | stack - 0x2bf8
  let mut v71: struct_16; // q1 | stack - 0x2bf0
  let mut v72: struct_16; // q0 | stack - 0x2be0
  let mut v73: u64; // d0 | stack - 0x2bd0
  let mut v74: u64; // q0 | stack - 0x2bc8
  let mut v75: u64; // d1 | stack - 0x2bc0
  let mut v76: u64; // q1 | stack - 0x2bb8
  let mut v77: u64; // q0 | stack - 0x2ba8
  let mut v78: u64; // d1 | stack - 0x2b90 | x8
  let mut v79: [u8; 16]; // q1 | stack - 0x2b80
  let mut v80: [u8; 16]; // q0 | stack - 0x2b70
  let mut v81: u64; // d0 | stack - 0x2b60
  let mut v82: u64; // q0 | stack - 0x2b58
  let mut v83: u64; // d1 | stack - 0x2b50
  let mut v84: u64; // q1 | stack - 0x2b48
  let mut v85: u64; // d0 | stack - 0x2b40
  let mut v86: u64; // q0 | stack - 0x2b38
  let mut v87: u64; // stack - 0x2060
  let mut v88: *mut *mut u64; // stack - 0x1780 | x8
  let mut v89: *mut u64; // stack - 0x1778 | x0 | x21
  let mut v90: u64; // stack - 0x1760 | x8
  let mut v91: u64; // d0 | q1 | stack - 0x1740
  let mut v92: u64; // d1 | stack - 0x1738 | stack - 0xa8
  let mut v93: u64; // q1 | stack - 0x1730 | stack - 0xa0
  let mut v94: [u8; 16]; // q0 | q2 | stack - 0x1728 | stack - 0x98
  let mut v95: u64; // d0 | stack - 0x1718
  let mut v96: u64; // q0 | stack - 0x1710
  let mut v97: u64; // d1 | stack - 0x1708
  let mut v98: u64; // q1 | stack - 0x1700
  let mut v99: u64; // stack - 0x16f8 | x8
  let mut v100: [u8; 16]; // d0 | q0 | q1 | q3 | stack - 0x16c0 | stack - 0x40b0
  let mut v101: u64; // d0 | stack - 0x16b0 | stack - 0x40a0
  let mut v102: u64; // q0 | stack - 0x16a8 | stack - 0x4098
  let mut v103: u64; // d1 | d3 | stack - 0x16a0 | stack - 0x4090
  let mut v104: u64; // q1 | q3 | stack - 0x1698 | stack - 0x4088
  let mut v105: u64; // d0 | d2 | stack - 0x1690 | stack - 0x4080
  let mut v106: u64; // q0 | q2 | stack - 0x1688 | stack - 0x4078
  let mut v107: u64; // d1 | d3 | stack - 0x1680 | stack - 0x4070
  let mut v108: u64; // q1 | q3 | stack - 0x1678 | stack - 0x4068
  let mut v109: u64; // d0 | stack - 0x1670 | stack - 0x4060 | x8
  let mut v110: u64; // q0 | stack - 0x1668 | stack - 0x4058
  let mut v111: u64; // d1 | stack - 0x1660 | stack - 0x4050
  let mut v112: [u8; 7]; // stack - 0x1658
  let mut v113: u8; // stack - 0x1651
  let mut v114: [u8; 7]; // stack - 0x1650
  let mut v115: u8; // stack - 0x1649
  let mut v116: [u8; 7]; // stack - 0x1648
  let mut v117: u8; // stack - 0x1641
  let mut v118: u64; // stack - 0x1640 | stack - 0x4030 | x8
  let mut v119: [u8; 7]; // stack - 0x1638
  let mut v120: *mut i64; // d0 | stack - 0x1540 | stack - 0x1758
  let mut v121: u64; // q0 | stack - 0x1538 | stack - 0x1750
  let mut v122: u64; // d1 | stack - 0x1530 | stack - 0x1748
  let mut v123: u64; // q1 | stack - 0x1528 | stack - 0x1740
  let mut v124: [u8; 16]; // q0 | stack - 0x1510 | stack - 0x1728
  let mut v125: u64; // d0 | stack - 0x1500 | stack - 0x1718
  let mut v126: u64; // q0 | stack - 0x14f8 | stack - 0x1710
  let mut v127: u64; // d1 | stack - 0x14f0 | stack - 0x1708
  let mut v128: u64; // q1 | stack - 0x14e8 | stack - 0x1700
  let mut v129: u64; // stack - 0x14e0 | stack - 0x16f8 | x8
  let mut v130: u64; // stack - 0x1060
  let mut v131: u64; // q1 | stack - 0xa0
  let mut v132: [u8; 16]; // q2 | stack - 0x98
  let mut v133: *mut u64; // stack - 0x80 | x0 | x25
  let mut v134: *mut [u8; 16]; // stack - 0x78 | x0 | x26
  
  v130 = 0;
  v87 = 0;
  v68 = 0;
  v61 = 0;
  __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools25create_base_tool_registry(v19,a17);
  v42 = *((a4 as i64 + 0x10) as *mut i64);
  v43 = *((a4 as i64 + 0x38) as *mut *mut *const ());
  if (*v43)(a3 + (v42 - 1 & 0xfffffffffffffff0) + 0x10) != 0 {
    __RINvMsd_CsjRfj4QlNGuc_5toolsNtB6_12ToolRegistry3addNtNtB6_14delta_settings17DeltaSettingsToolECsaMBZRxWanwt_11local_turns(v19);
  }
  v109 = v61;
  v110 = v62;
  v111 = v63;
  v113 = ((v64 as u64) >> 0x38) as u8;
  v112 = v64 as [u8; 7];
  v115 = ((v65 as u64) >> 0x38) as u8;
  v114 = v65 as [u8; 7];
  v117 = ((v66 as u64) >> 0x38) as u8;
  v116 = v66 as [u8; 7];
  v118 = v67;
  v101 = v53;
  v102 = v54;
  v103 = v55;
  v104 = v56;
  v105 = v57;
  v106 = v58;
  v107 = v59;
  v108 = v60;
  v20._0_16_ = v19._0_16_;
  v100._0_16_ = v52._0_16_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8) as *mut u64;
  if v32 != core::ptr::null_mut__ { // branch-flip
    v18 = a18;
    v32[1] = 1;
    v32[0xe] = v109;
    v32[0xf] = v110;
    v32[0x10] = v111;
    v32[0x11] = CONCAT17(v113,v112);
    v32[0x12] = CONCAT17(v115,v114);
    v32[0x13] = CONCAT17(v117,v116);
    v32[0x14] = v118;
    v32[6] = v101;
    v32[7] = v102;
    v32[8] = v103;
    v32[9] = v104;
    v32[10] = v105;
    v32[0xb] = v106;
    v32[0xc] = v107;
    v32[0xd] = v108;
    *(&mut v32[2] as *mut [u8; 16]) = v20._0_16_;
    *(&mut v32[4] as *mut [u8; 16]) = v100._0_16_;
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,a1);
    v39 = a16;
    v36 = a15;
    v2 = *(&mut v18[1] as *mut u32);
    v3 = *((v18 as i64 + 0xc) as *mut u32);
    v45 = v18[2];
    if (v45 != 0xffffffffffffffff && (v42 = *((v45 + 8) as *mut i64), *((v45 + 8) as *mut i64) = v42 + 1, v42 < 0)) {
      (*(SoftwareBreakpoint(1,0x1015db37c) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    *v32 = 2;
    __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeCsaMBZRxWanwt_11local_turns(v21,a15,*(a15[1] as *mut u64));
    v22 = (*(*v39 as *mut i64) + 0x10) as *mut i64;
    v7._0_16_ = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedbEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECsaMBZRxWanwt_11local_turns(&mut v22);
    v40 = SUB168(v7._0_16_,8);
    v44 = SUB168(v7._0_16_,0);
    if v40 != core::ptr::null_mut__ {
      v42 = *v44;
      *v44 = v42 + 1;
      if v42 < 0 {
        (*(SoftwareBreakpoint(1,0x1015db37c) as *mut *const ()))();
        return;
      }
      v1 = *v40 as *mut i64;
      if v1 == &mut v44[2] {
        *v40 = 3;
      }
      if v1 != &mut v44[2] {
        v42 = *v44;
        *v44 = v42 + -1;
        LORelease();
        if v42 == 1 {
          DataMemoryBarrier(2,1);
          v22 = v44;
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedbEE9drop_slowCsaMBZRxWanwt_11local_turns(&mut v22);
        }
      }
    }
    *(v39[1] as *mut i64) = v44[2];
    v4 = *(&mut v44[3] as *mut u8);
    v22 = v44;
    memcpy(v23,v20,0x1420);
    v73 = *a2;
    v74 = a2[1];
    v75 = a2[2];
    v76 = a2[3];
    v69 = (*a8).field_0x0;
    v70 = (*a8).field_0x8;
    v71 = a8[1];
    v72 = a8[2];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1578,8) as *mut u64;
    if v33 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015db330 */ panic!("kuna: unstructured goto to label_1015db330");
    }
    v17 = a14;
    v16 = a13;
    v15 = a12;
    v14 = a11;
    v13 = a10;
    v12 = a9;
    *v33 = 1;
    v33[1] = 1;
    memcpy(&mut v33[2],v23,0x1470);
    *(&mut v33[0x290] as *mut u32) = v2;
    *((v33 as i64 + 0x1484) as *mut u32) = v3;
    v33[0x291] = v45;
    v48 = v18[4];
    v33[0x292] = v18[3];
    v33[0x293] = v48;
    v33[0x294] = a3;
    v33[0x295] = a4 as u64;
    v33[0x296] = a5;
    v33[0x297] = a6;
    v33[0x298] = a7;
    v48 = v12[1];
    v49 = v12[2];
    v51 = v12[3];
    v33[0x299] = *v12;
    v33[0x29a] = v48;
    v33[0x29b] = v49;
    v33[0x29c] = v51;
    v48 = *(v13[1] as *mut u64);
    v49 = *(&mut v13[1][8] as *mut u64);
    *(&mut v33[0x29d] as *mut [u8; 16]) = *v13;
    v33[0x29f] = v48;
    v33[0x2a0] = v49;
    v33[0x2a1] = v14;
    v33[0x2a2] = v15;
    v33[0x2a3] = v16;
    v33[0x2a4] = v17;
    v33[0x2a5] = v32 as u64;
    *(&mut v33[0x2a6] as *mut [u8; 16]) = v21._0_16_;
    v33[0x2a8] = v78;
    v33[0x2a9] = 0;
    v33[0x2ab] = 0;
    *(&mut v33[0x2ac] as *mut u8) = 0xff;
    *(&mut v33[0x2ae] as *mut u8) = v4;
    v26 = v33;
    v42 = *v44;
    *v44 = v42 + -1;
    LORelease();
    if v42 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedbEE9drop_slowCsaMBZRxWanwt_11local_turns(&mut v22);
    }
    __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread24generation_state_changes(&mut v24,a1);
    v21._0_16_ = *v39;
    v78 = *(v39[1] as *mut u64);
    if (v45 != 0xffffffffffffffff && (v42 = *((v45 + 8) as *mut i64), *((v45 + 8) as *mut i64) = v42 + 1, v42 < 0)) {
      (*(SoftwareBreakpoint(1,0x1015db37c) as *mut *const ()))();
      return;
    }
    v44 = *v18 as *mut i64;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v22,v44,0x1095a6b78);
    v125 = v95;
    v126 = v96;
    v127 = v97;
    v128 = v98;
    v129 = v99;
    v120 = v22;
    v121 = v29._0_8_;
    v122 = v29._8_8_;
    v123 = v91;
    v124._0_16_ = v94._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x290,8) as *mut ();
    if v34 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015db33c */ panic!("kuna: unstructured goto to label_1015db33c");
    }
    memcpy(v34,v20,0x1f8);
    *((v34 as i64 + 0x1f8) as *mut u32) = v2;
    *((v34 as i64 + 0x1fc) as *mut u32) = v3;
    *((v34 as i64 + 0x200) as *mut u64) = v45;
    v50 = v18[4];
    *((v34 as i64 + 0x208) as *mut u64) = v18[3];
    *((v34 as i64 + 0x210) as *mut u64) = v50;
    *((v34 as i64 + 600) as *mut u64) = v81;
    *((v34 as i64 + 0x260) as *mut u64) = v82;
    *((v34 as i64 + 0x268) as *mut u64) = v83;
    *((v34 as i64 + 0x270) as *mut u64) = v84;
    *((v34 as i64 + 0x278) as *mut u64) = v85;
    *((v34 as i64 + 0x280) as *mut u64) = v86;
    *((v34 as i64 + 0x218) as *mut u64) = v21._0_8_;
    *((v34 as i64 + 0x220) as *mut u64) = v21._8_8_;
    *((v34 as i64 + 0x228) as *mut u64) = v78;
    *((v34 as i64 + 0x230) as *mut u64) = v24;
    *((v34 as i64 + 0x238) as *mut [u8; 16]) = v79._0_16_;
    *((v34 as i64 + 0x248) as *mut [u8; 16]) = v80._0_16_;
    *((v34 as i64 + 0x288) as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_86;
    if v35 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015db348 */ panic!("kuna: unstructured goto to label_1015db348");
    }
    (*v35).field_0x0 = v34;
    (*v35).field_0x8 = 0x1095a48f8;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(&mut v25,&mut v44[0x53],v35,0x1095a4918,0x1095a6b78);
    memcpy(v21,a1,0x1420);
    v88 = &mut v26;
    v89 = v32;
    v31._0_16_ = *v36;
    v90 = *(v36[1] as *mut u64);
    v44[0xad] = v44[0xad] + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs9gzNNEMJy83_12delta_runner12thread_turns11ThreadTurnsECsaMBZRxWanwt_11local_turns(v27,&mut v44[5]);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,v27);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v29,v27);
    v33 = v26;
    v45 = *v26;
    *v26 = v45 + 1;
    v22 = v44;
    if 0xffffffffffffffff <= v45 {
      (*(SoftwareBreakpoint(1,0x1015db37c) as *mut *const ()))();
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
    if v36 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015db354 */ panic!("kuna: unstructured goto to label_1015db354");
    }
    __RNvXs_NtCsjRfj4QlNGuc_5tools17diff_highlightingNtB4_20DiffHighlighterCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v20[8]);
    v10._8_8_ = 0;
    v10._0_8_ = v20._8_8_;
    v20._0_16_ = v10._0_16_ << 0x40;
    v7._8_8_ = v108;
    v7._0_8_ = v107;
    *(v36[4] as *mut u64) = v103;
    *(&mut v36[4][8] as *mut u64) = v104;
    *(v36[5] as *mut u64) = v105;
    *(&mut v36[5][8] as *mut u64) = v106;
    v36[6] = v7._0_16_;
    v36[2] = v100._0_16_;
    *(v36[3] as *mut u64) = v101;
    *(&mut v36[3][8] as *mut u64) = v102;
    v46._8_8_ = 1;
    v46._0_8_ = 1;
    *v36 = v46._0_16_;
    v36[1] = v20._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(200,8) as *mut u64;
    if v37 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015db360 */ panic!("kuna: unstructured goto to label_1015db360");
    }
    v38 = (*dat_1099fcff8)() as *mut struct_12;
    if (*v38).field_0x10 != 0x1 { // branch-flip
      v7._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v41 = SUB168(v7._0_16_,8);
      v42 = SUB168(v7._0_16_,0);
      (*v38).field_0x8 = v41;
      (*v38).field_0x10 = 1;
    }
    else {
      v42 = (*v38).field_0x0;
      v41 = (*v38).field_0x8;
    }
    v7._0_16_ = dat_1095a4c48;
    v114 = ((dat_1095a4c38 as u64) >> 8) as [u8; 7];
    v113 = dat_1095a4c38 as u8;
    v116 = ((dat_1095a4c40 as u64) >> 8) as [u8; 7];
    v115 = dat_1095a4c40 as u8;
    *v37 = 1;
    v37[1] = 1;
    v8._8_7_ = v112;
    v8._0_8_ = v111;
    v8[0xf] = v113;
    *((v37 as i64 + 0x79) as *mut u64) = v109;
    *((v37 as i64 + 0x81) as *mut u64) = v110;
    *((v37 as i64 + 0x39) as *mut u64) = v101;
    *((v37 as i64 + 0x41) as *mut u64) = v102;
    *((v37 as i64 + 0x49) as *mut u64) = v103;
    *((v37 as i64 + 0x51) as *mut u64) = v104;
    *((v37 as i64 + 0x59) as *mut u64) = v105;
    *((v37 as i64 + 0x61) as *mut u64) = v106;
    *((v37 as i64 + 0x69) as *mut u64) = v107;
    *((v37 as i64 + 0x71) as *mut u64) = v108;
    *((v37 as i64 + 0x19) as *mut u64) = v20._0_8_;
    *((v37 as i64 + 0x21) as *mut u64) = v20._8_8_;
    *((v37 as i64 + 0x29) as *mut [u8; 16]) = v100._0_16_;
    (*v38).field_0x0 = v42 + 1;
    v119 = SUB167(v7._0_16_,9);
    v118 = SUB168(v7._0_16_,1);
    v117 = SUB161(v7._0_16_,0);
    v37[2] = 0;
    *(&mut v37[3] as *mut u8) = 0xff;
    *(&mut v37[0x15] as *mut [u8; 16]) = v7._0_16_;
    *((v37 as i64 + 0x89) as *mut [u8; 16]) = v8._0_16_;
    v9[7] = v115;
    v9._0_7_ = v114;
    v9._8_7_ = v116;
    v9[0xf] = v117;
    *((v37 as i64 + 0x99) as *mut [u8; 16]) = v9._0_16_;
    v37[0x17] = v42;
    v37[0x18] = v41;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut [u8; 16];
    if v39 != core::ptr::null_mut__ {
      __RNvXs6_CsjRfj4QlNGuc_5toolsNtB5_15ToolOutputCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v20[8]);
      v11._8_8_ = 0;
      v11._0_8_ = v20._8_8_;
      v20._0_16_ = v11._0_16_ << 0x40;
      v6._8_8_ = v104;
      v6._0_8_ = v103;
      v5._8_8_ = v102;
      v5._0_8_ = v101;
      v39[4] = v6._0_16_;
      *(v39[5] as *mut u64) = v105;
      *(&mut v39[5][8] as *mut u64) = v106;
      *(v39[6] as *mut u64) = v107;
      *(&mut v39[6][8] as *mut u64) = v108;
      *(v39[2] as *mut u64) = v100._0_8_;
      *(&mut v39[2][8] as *mut u64) = v100._8_8_;
      v39[3] = v5._0_16_;
      v47._8_8_ = 1;
      v47._0_8_ = 1;
      *(v39[7] as *mut u64) = v109;
      *v39 = v47._0_16_;
      v39[1] = v20._0_16_;
      v30 = v36;
      v133 = v37;
      v134 = v39;
      __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns3new(v20,v21,v33,0x1095a61e0,v32,&mut v30,v31,0,0);
      if v29._8_8_ != -1 {
        v42 = *((v29._8_8_ + 8) as *mut i64);
        *((v29._8_8_ + 8) as *mut i64) = v42 + -1;
        LORelease();
        if v42 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29._8_8_,0x50,8);
        }
      }
      if v44[0x29] != 0 { // branch-flip
        v91 = *((v44[0x28] + v44[0x29] * 8 + -8) as *mut u64);
      }
      else {
        v91 = 0;
      }
      v92 = v28;
      v93 = v131;
      v94._0_16_ = v132._0_16_;
      v29._0_16_ = dat_107d9c440;
      v22 = CONCAT44(v22._4_4_,5) as *mut i64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v44,&mut v22);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs9gzNNEMJy83_12delta_runner12thread_turns11ThreadTurnsECsaMBZRxWanwt_11local_turns(&mut v22,&mut v44[5],v27,v20);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v44);
      v7._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCsaMBZRxWanwt_11local_turns10LocalTurnsE9subscribeNtNtCs9gzNNEMJy83_12delta_runner12thread_turns11ThreadTurnsNtB1L_16ThreadTurnsEventNCNvMs4_BV_BT_3news_0EBV_(v18,&mut v22);
      (*a0).field_0xb0 = v25;
      (*a0).field_0xb8 = v77;
      (*a0).field_0xc8 = v22;
      (*a0).field_0xd0 = v29._0_8_;
      (*a0).field_0xc0 = v26;
      (*a0).field_0xd8 = v29._8_8_;
      (*a0).field_0xe0 = v91;
      (*a0).field_0x0 = 0;
      (*a0).field_0xe8 = 0;
      (*a0).field_0x18 = 0;
      (*a0).field_0x70 = 0xff;
      (*a0).field_0x80 = 0xff;
      (*a0).field_0x90 = 0xff;
      (*a0).field_0xa0 = 0xff;
      (*a0).field_0x100 = SUB168(v7._0_16_,0);
      (*a0).field_0x108 = SUB168(v7._0_16_,8);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
// label_1015db330:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1578);
// label_1015db33c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x290);
// label_1015db348:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_1015db354:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
// label_1015db360:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,200);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
  (*(SoftwareBreakpoint(1,0x1015db37c) as *mut *const ()))();
  return;
}
