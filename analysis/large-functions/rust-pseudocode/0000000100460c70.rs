// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100460c70
// Symbol: __RNvMs1_NtCs8hsSsqM5tuH_9delta_app18native_thread_viewNtB5_16NativeThreadView30reconcile_active_subthread_tab
// Demangled: <delta_app::native_thread_view::NativeThreadView>::reconcile_active_subthread_tab

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs8hsSsqM5tuH_9delta_app18native_thread_viewNtB5_16NativeThreadView30reconcile_active_subthread_tab(mut a0: i64, mut a1: u64, mut a2: *mut u64) // return-dupe x3
{
  let mut v1: *mut i64; // stack - 0x1828 | x22
  let mut v2: i64; // x9
  let mut v3: u32; // stack - 0x14f8 | stack - 0x17a0 | stack - 0x1804 | w1 | w22
  let mut v4: u32; // stack - 0x1808 | w2
  let mut v5: u32; // stack - 0x14f8 | stack - 0x17a0 | w24
  let mut v6: u8; // w9
  let mut v7: [u8; 16]; // q1 | stack - 0x17b3 | stack - 0x17b7 | stack - 0x17b8 | stack - 0x17bf | stack - 0x17c0 | w13 | x1:x0
  let mut v8: [u8; 16]; // q1 | stack - 0x1518 | stack - 0x17b3 | stack - 0x17b7 | stack - 0x17b8
  let mut v9: [u8; 16]; // q0 | stack - 0x1527 | stack - 0x1528 | stack - 0x1760 | w1 | w2 | w8 | x0 | x20 | x22 | x23 | x24 | x25 | x8 | x9
  let mut v10: [u8; 16]; // q0 | stack - 0x14e0 | stack - 0x14e4 | stack - 0x14e8 | stack - 0x1704
  let mut v11: [u8; 16]; // q0 | stack - 0x14e0 | stack - 0x14e4 | stack - 0x14e8 | stack - 0x1704
  let mut v12: u8; // stack - 0x17c8 | w8
  let mut v13: *mut *mut i64; // stack - 0x1520 | x19 | x8
  let mut v14: [u8; 8]; // stack - 0x1750 | x19
  let mut v15: *mut *mut *mut *mut *mut u64; // stack - 0x1530 | stack - 0x1760 | stack - 0x1810 | x27 | x8
  let mut v16: u32; // stack - 0x14f8 | stack - 0x17a0 | w24
  let mut v17: u8; // stack - 0x1528 | w8
  let mut v18: [u8; 8]; // stack - 0x16e8
  let mut v19: *mut *mut *mut *mut *mut u64; // d0 | stack - 0x16e0 | stack - 0x179c | stack - 0x17d0 | x9
  let mut v20: [u8; 16]; // q0 | stack - 0x1508 | stack - 0x17b0 | x0 | x19 | x27 | x8
  let mut v21: *mut *mut *mut *mut *mut u64; // d0 | stack - 0x1528 | stack - 0x16e0 | stack - 0x17d0 | x11
  let mut v22: [u8; 8]; // stack - 0x16b0
  let mut v23: [*mut *mut *mut *mut *mut *mut u8; 3]; // stack - 0x78 | x10 | x8 | x9
  let mut v24: *mut i64; // stack - 0x80 | x8 | x9
  let mut v25: *mut *mut *mut *mut *mut *mut u8; // stack - 0x88 | x10 | x8
  let mut v26: u32; // stack - 0x14f0 | stack - 0x179c
  let mut v27: [u8; 8]; // stack - 0x1670
  let mut v28: *mut *mut *mut *mut *mut u8; // d0 | stack - 0x1800
  let mut v29: i64; // stack - 0x1738 | x27
  let mut v30: *mut *mut *mut *mut *mut u8; // stack - 0x90
  let mut v31: [u8; 8]; // stack - 0x1630
  let mut v32: *mut u64; // stack - 0x1518 | stack - 0x1748 | x23 | x24 | x26 | x8
  let mut v33: [i64; 2]; // stack - 0x1720 | x26
  let mut v34: [u8; 8]; // stack - 0x15f0
  let mut v35: [u8; 8]; // stack - 0x15b0
  let mut v36: [u8; 8]; // stack - 0x1570
  let mut v37: i64; // stack - 0x1720 | stack - 0x1738 | stack - 0x1758 | tmp_ldxn | x0 | x19 | x20 | x24 | x25 | x26 | x27 | x8
  let mut v38: i64; // stack - 0x1508 | tmp_ldxn | x0 | x1 | x22 | x24 | x25 | x26 | x8
  let mut v39: u64; // x0 | x21
  let mut v40: u32; // w8
  let mut v41: *mut u64; // stack - 0x1510 | stack - 0x1518 | stack - 0x1728 | stack - 0x1730 | stack - 0x1748 | x19 | x20 | x22 | x23 | x24 | x26 | x8
  let mut v42: *mut u64; // stack - 0x1500 | stack - 0x1518 | stack - 0x1730 | stack - 0x1740 | stack - 0x1748 | x20 | x22 | x23 | x24 | x25 | x26 | x8
  let mut v43: *mut u64; // stack - 0x1500 | stack - 0x1730 | stack - 0x1748 | x22 | x23 | x25 | x26 | x8
  let mut v44: i64; // x24
  let mut v45: *mut *mut *mut *mut *mut u64; // stack - 0x1530 | stack - 0x1760 | stack - 0x1810 | x27
  let mut v46: *mut *const (); // pc | x27
  let mut v47: u64; // stack - 0x1508 | stack - 0x1540 | stack - 0x1580 | stack - 0x15c0 | stack - 0x1600 | stack - 0x1640 | stack - 0x1680 | stack - 0x1758 | x19 | x2 | x22 | x23 | x24 | x25 | x26 | x27
  let mut v48: u64; // q0 | stack - 0x17f8
  let mut v49: [u8; 16]; // q1 | stack - 0x17f0
  let mut v50: [u8; 16]; // q0 | stack - 0x17e0
  let mut v51: u8; // stack - 0x17c8 | w8
  let mut v52: [u8; 7]; // stack - 0x17c7
  let mut v53: u8; // stack - 0x17c0
  let mut v54: [u8; 7]; // stack - 0x17bf
  let mut v55: u8; // stack - 0x17b8
  let mut v56: i32; // stack - 0x17b7 | w13
  let mut v57: [u8; 3]; // stack - 0x17b3
  let mut v58: [u8; 16]; // q0 | stack - 0x16c0 | stack - 0x17b0 | x12 | x13
  let mut v59: u32; // stack - 0x179c
  let mut v60: u32; // stack - 0x1798
  let mut v61: u32; // stack - 0x14ec | stack - 0x16d8 | stack - 0x1708 | stack - 0x1794 | stack - 0x1798
  let mut v62: u32; // stack - 0x14e8 | stack - 0x16d4 | stack - 0x1704 | stack - 0x1790 | stack - 0x1794 | stack - 0x17c8 | w8
  let mut v63: u32; // stack - 0x178c
  let mut v64: u32; // stack - 0x1788
  let mut v65: u32; // stack - 0x16c8 | stack - 0x1784 | stack - 0x1788
  let mut v66: u64; // stack - 0x1780
  let mut v67: [u8; 16]; // q0 | stack - 0x1778
  let mut v68: [u8; 8]; // q1 | stack - 0x1750 | x19
  let mut v69: *mut u64; // stack - 0x1740 | x20
  let mut v70: *mut u64; // stack - 0x1730 | x19 | x22 | x23 | x25 | x8
  let mut v71: *mut u64; // stack - 0x1728 | x19 | x8
  let mut v72: u64; // d0 | stack - 0x1710 | stack - 0x179c
  let mut v73: u32; // stack - 0x14ec | stack - 0x1708
  let mut v74: u32; // stack - 0x14e8 | stack - 0x1704
  let mut v75: [u8; 12]; // stack - 0x1700
  let mut v76: u32; // stack - 0x14ec | stack - 0x16d8 | stack - 0x1790 | stack - 0x1798
  let mut v77: u32; // stack - 0x14e8 | stack - 0x16d4 | stack - 0x178c | stack - 0x1794
  let mut v78: u64; // d1 | stack - 0x16d0 | stack - 0x17c0
  let mut v79: u32; // stack - 0x16c8 | stack - 0x1788
  let mut v80: u32; // stack - 0x16c4
  let mut v81: [u8; 16]; // q0 | stack - 0x16c0 | stack - 0x1778 | stack - 0x17b0
  let mut v82: u8; // stack - 0x16a8 | w8
  let mut v83: u64; // stack - 0x1680 | x19
  let mut v84: i64; // stack - 0x1678 | x8
  let mut v85: u8; // stack - 0x1668 | w8
  let mut v86: u64; // stack - 0x1640 | x19
  let mut v87: i64; // stack - 0x1638 | x8
  let mut v88: u8; // stack - 0x1628 | w8
  let mut v89: u64; // stack - 0x1600 | x27
  let mut v90: i64; // stack - 0x15f8 | x8
  let mut v91: u8; // stack - 0x15e8 | w8
  let mut v92: u64; // stack - 0x15c0 | x26
  let mut v93: i64; // stack - 0x15b8 | x8
  let mut v94: u8; // stack - 0x15a8 | w8
  let mut v95: u64; // stack - 0x1580 | x27
  let mut v96: i64; // stack - 0x1578 | x8
  let mut v97: u8; // stack - 0x1568 | w8
  let mut v98: u64; // stack - 0x1540 | x26
  let mut v99: i64; // stack - 0x1538 | x8
  let mut v100: [u8; 7]; // stack - 0x1527
  let mut v101: *mut *mut i64; // q0 | stack - 0x1520 | x19 | x8
  let mut v102: *mut u64; // stack - 0x1518 | x22 | x23 | x26 | x8
  let mut v103: *mut u64; // stack - 0x1510 | x10 | x20
  let mut v104: u32; // stack - 0x14f8 | w22 | w24
  let mut v105: u32; // stack - 0x14f4 | stack - 0x17a0
  let mut v106: u32; // stack - 0x14ec | stack - 0x1798
  let mut v107: u32; // stack - 0x14e8 | stack - 0x1794
  let mut v108: u32; // stack - 0x14e4 | stack - 0x1790
  let mut v109: u64; // q0 | stack - 0x14e0 | stack - 0x178c
  let mut v110: u64; // stack - 0x1060
  
  v110 = 0;
  v1 = (a0 + 0x3048) as *mut i64;
  v28 = *v1 as *mut *mut *mut *mut *mut u8;
  v48 = *((a0 + 0x3050) as *mut u64);
  v49._0_16_ = *((a0 + 0x3058) as *mut [u8; 16]);
  v50._0_16_ = *((a0 + 0x3068) as *mut [u8; 16]);
  v45 = *a2 as *mut *mut *mut *mut *mut u64;
  v3 = *((a0 + 0x31a0) as *mut u32);
  v4 = *((a0 + 0x31a4) as *mut u32);
  v7._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v3,v4);
  if (SUB168(v7._0_16_,0) != 0 && ((**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v15), CONCAT71(v100,v17) == -0x615ad39a98d3c5ba && v15 == 0x58e4a53c89d506e6 as *mut *mut *mut *mut *mut u64)) {
    __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane13active_thread(&mut v16,SUB168(v7._0_16_,0));
    v40 = v62 & 0xff;
    if v62 as u8 != 0x2 {
      v19 = CONCAT44(v61,v60) as *mut *mut *mut *mut *mut u64;
      v78 = CONCAT44(v65,v64);
      v77 = v63;
      v76 = v62;
      v80 = ((v66 as u64) >> 0x20) as u32;
      v79 = v66 as u32;
      v81._0_16_ = v67._0_16_;
      v7._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v3,v4);
      if SUB168(v7._0_16_,0) != 0 {
        (**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v15);
        if CONCAT71(v100,v17) == -0x615ad39a98d3c5ba && v15 == 0x58e4a53c89d506e6 as *mut *mut *mut *mut *mut u64 {
          __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane15subthread_views(&mut v17,SUB168(v7._0_16_,0));
          v52 = ((v18 as u64) >> 8) as [u8; 7];
          v51 = v18 as u8;
          v54 = ((&mut v19 as u64) >> 8) as [u8; 7];
          v53 = SUB81(&mut v19,0);
          v21 = &mut v15 as *mut *mut *mut *mut *mut u64; // branch-flip
          v15 = v45;
          if v102 != core::ptr::null_mut__ {
            v41 = v103;
            v24 = v20 as *mut i64;
            v23[0] = &mut v21 as *mut *mut *mut *mut *mut *mut u8;
            loop {
              loop {
                loop {
                  if v102 == v41 {
                    /* kuna: unstructured goto to label_100460ed8 */ panic!("kuna: unstructured goto to label_100460ed8");
                  }
                  v42 = &mut v102[2];
                  v47 = v20._0_8_;
                  v7._0_16_ = (**((v102[1] + 0x68) as *mut *mut *const ()))(*v102);
                  v37 = SUB168(v7._0_16_,0);
                  (**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(v9);
                  v102 = v42;
                  if !(v37 == 0) {
                    break;
                  }
                }
                if !(v9._8_8_ != 0x5066a64fdac6de77 || v9._0_8_ as *mut *mut *mut *mut u8 != 0x37bf07915182558c as *mut *mut *mut *mut u8) {
                  break;
                }
              }
              v47 = *((v47 + 0x38) as *mut u64);
              __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v22,v37);
              v84 = v37 + 0x1450;
              v83 = v47;
              if !((v82 == 0x2 || (__RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNtNtNtBb_4iter8adapters10filter_map19filter_map_try_foldTNtCs6GMvA002GQE_4pane6PaneIdNtCsd3o7nXBhynO_6thread8ThreadIdRNtNtCsknDSj2gI8Pz_4gpui4view7AnyViewETB1O_B2g_INtNtNtB2R_3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEEuINtNtB9_12control_flow11ControlFlowuENCNvMs1_B47_B45_15subthread_views0NCINvNvNtNtNtBX_6traits8iterator8Iterator3any5checkB3o_NCNCNvB5R_30reconcile_active_subthread_tab00E0E0INtB7_5FnMutTuB1N_EE8call_mutB49_(v23,v22) & 1 == 0))) {
                break;
              }
            }
// label_100460fc8:
            v52 = (CONCAT44(v77,v76) >> 8) as [u8; 7];
            v51 = v76 as u8;
            v54 = ((v78 as u64) >> 8) as [u8; 7];
            v53 = v78 as u8;
            v57 = ((v80 as u32) >> 8) as [u8; 3];
            v56 = (CONCAT44(v80,v79) >> 8) as i32;
            v55 = v79 as u8;
            v37 = CONCAT71(v100,v17);
            v21 = v19;
            v58._0_16_ = v81._0_16_;
            v13 = v101;
          }
          else {
// label_100460ed8:
            v102 = core::ptr::null_mut__;
            v37 = CONCAT71(v100,v17);
            if v37 != 0 {
              v46 = v101[3] as *mut *const ();
              v38 = (*v46)(v37);
              if v38 != 0 {
                loop {
                  v102 = *((v38 + 8) as *mut *mut u64);
                  v2 = *((v38 + 0x10) as *mut i64);
                  v44 = v2 * 0x10;
                  v103 = &mut v102[v2 * 2];
                  v20._0_8_ = v38;
                  v25 = &mut v21 as *mut *mut *mut *mut *mut *mut u8;
                  v30 = v20 as *mut *mut *mut *mut *mut u8;
                  if v2 != 0 {
                    v41 = v102;
                    loop {
                      v42 = &mut v41[2];
                      v47 = v20._0_8_;
                      v102 = v42;
                      v7._0_16_ = (**((v41[1] + 0x68) as *mut *mut *const ()))(*v41);
                      v38 = SUB168(v7._0_16_,0);
                      (**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v24);
                      if (v38 != 0 && (v23[0] == 0x5066a64fdac6de77 as *mut *mut *mut *mut *mut *mut u8 && v24 == 0x37bf07915182558c as *mut i64)) {
                        v41 = *((v47 + 0x38) as *mut *mut u64);
                        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v9,v38);
                        v71 = (v38 + 0x1450) as *mut u64;
                        v70 = v41;
                        if v9[8] != 0x2 {
                          if __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNtNtNtBb_4iter8adapters10filter_map19filter_map_try_foldTNtCs6GMvA002GQE_4pane6PaneIdNtCsd3o7nXBhynO_6thread8ThreadIdRNtNtCsknDSj2gI8Pz_4gpui4view7AnyViewETB1O_B2g_INtNtNtB2R_3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEEuINtNtB9_12control_flow11ControlFlowuENCNvMs1_B47_B45_15subthread_views0NCINvNvNtNtNtBX_6traits8iterator8Iterator3any5checkB3o_NCNCNvB5R_30reconcile_active_subthread_tab00E0E0INtB7_5FnMutTuB1N_EE8call_mutB49_(&mut v25,v9) & 1 != 0 {
                            /* kuna: unstructured goto to label_100460fc8 */ panic!("kuna: unstructured goto to label_100460fc8");
                          }
                        }
                      }
                      v44 -= 0x10;
                      v41 = v42;
                      if !(v44 != 0) {
                        break;
                      }
                    }
                  }
                  v38 = (*v46)(v37);
                  if !(v38 != 0) {
                    break;
                  }
                }
              }
              v13 = v101;
              v37 = CONCAT71(v100,v17);
              if v37 != 0 {
                if *v101 as *mut *const () != core::ptr::null_mut__ {
                  (*(*v101 as *mut *const ()))(v37);
                }
                if v13[1] != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v13[1],v13[2]);
                }
              }
              v100 = 0;
              v17 = b'\0';
            }
            v102 = core::ptr::null_mut__;
            if v20._8_8_ as *mut u64 != core::ptr::null_mut__ {
              v24 = &mut v26 as *mut i64;
              v23[0] = &mut v21 as *mut *mut *mut *mut *mut *mut u8;
              v41 = CONCAT44(v105,v104) as *mut u64;
              v42 = v20._8_8_ as *mut u64;
              while v42 != v41 {
                v43 = &mut v42[2];
                v37 = CONCAT44(v106,v26);
                v7._0_16_ = (**((v42[1] + 0x68) as *mut *mut *const ()))(*v42);
                v38 = SUB168(v7._0_16_,0);
                (**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(v9);
                if v38 != 0 {
                  if v9._8_8_ == 0x5066a64fdac6de77 && v9._0_8_ as *mut *mut *mut *mut u8 == 0x37bf07915182558c as *mut *mut *mut *mut u8 {
                    v47 = *((v37 + 0x38) as *mut u64);
                    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v27,v38);
                    v87 = v38 + 0x1450;
                    v86 = v47;
                    if (v85 != 0x2 && (__RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNtNtNtBb_4iter8adapters10filter_map19filter_map_try_foldTNtCs6GMvA002GQE_4pane6PaneIdNtCsd3o7nXBhynO_6thread8ThreadIdRNtNtCsknDSj2gI8Pz_4gpui4view7AnyViewETB1O_B2g_INtNtNtB2R_3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEEuINtNtB9_12control_flow11ControlFlowuENCNvMs1_B47_B45_15subthread_views0NCINvNvNtNtNtBX_6traits8iterator8Iterator3any5checkB3o_NCNCNvB5R_30reconcile_active_subthread_tab00E0E0INtB7_5FnMutTuB1N_EE8call_mutB49_(v23,v27) & 1 != 0)) {
                      v20._8_8_ = v43 as u64;
                      /* kuna: unstructured goto to label_100460fc8 */ panic!("kuna: unstructured goto to label_100460fc8");
                    }
                  }
                }
                v42 = v43;
              }
            }
            v20._8_8_ = 0;
            v51 = 2;
            v37 = CONCAT71(v100,v17);
            v13 = v101;
          }
          v101 = v13;
          if v37 != 0 {
            if *v13 as *mut *const () != core::ptr::null_mut__ {
              (*(*v13 as *mut *const ()))(v37);
            }
            if v13[1] != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v13[1],v13[2]);
            }
          }
          v40 = v51 as u32;
          v6 = *((a0 + 0x3050) as *mut u8);
          v12 = v51;
          /* kuna: unstructured goto to label_100461134 */ panic!("kuna: unstructured goto to label_100461134");
        }
      }
      /* kuna: unstructured goto to label_100461c3c */ panic!("kuna: unstructured goto to label_100461c3c");
    }
    v6 = *((a0 + 0x3050) as *mut u8);
    v12 = 2;
    v51 = 2;
// label_100461134:
    if v6 != 2 { // branch-flip
      if v12 != 2 {
        if ((*((a0 + 0x3070) as *mut i64) == v58._8_8_ && *((a0 + 0x3068) as *mut i64) == v58._0_8_ && (*v1 as *mut *mut *mut *mut *mut u64 == v21)) && (v6 == v12)) {
          if v12 & 1 != 0 { // branch-flip
            if *((a0 + 0x3059) as *mut i64) == CONCAT17(v55,v54) && *((a0 + 0x3051) as *mut i64) == CONCAT17(v53,v52) {
              return;
            }
          }
          else if (*((a0 + 0x3051) as *mut i64) == CONCAT17(v53,v52) && *((a0 + 0x3059) as *mut i64) == CONCAT17(v55,v54)) && *((a0 + 0x3061) as *mut i32) == v56 {
            return;
          }
        }
      }
    }
    else if v40 == 2 {
      return;
    }
    v7._1_7_ = v54;
    v7[0] = v53;
    v7[8] = v55;
    v7._9_4_ = v56;
    v7._13_3_ = v57;
    *v1 = v21 as i64;
    *((a0 + 0x3050) as *mut u64) = CONCAT71(v52,v51);
    *((a0 + 0x3058) as *mut [u8; 16]) = v7._0_16_;
    *((a0 + 0x3068) as *mut [u8; 16]) = v58._0_16_;
    v7._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v3,v4);
    if (SUB168(v7._0_16_,0) == 0 || ((**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v15), CONCAT71(v100,v17) != -0x615ad39a98d3c5ba || v15 != 0x58e4a53c89d506e6 as *mut *mut *mut *mut *mut u64)) {
      /* kuna: unstructured goto to label_100461c3c */ panic!("kuna: unstructured goto to label_100461c3c");
    }
    __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane15subthread_views(&mut v9[8],SUB168(v7._0_16_,0));
    v9._0_8_ = v45 as u64;
    v25 = &mut v28;
    v30 = v9 as *mut *mut *mut *mut *mut u8;
    if v32 != core::ptr::null_mut__ {
      v42 = v69;
      v24 = &mut v29;
      v23[0] = &mut v30;
      v41 = v32;
      v37 = v29;
      while  {
        v29 = v37;
        v41 != v42
      } {
        v43 = &mut v41[2];
        v7._0_16_ = (**((v41[1] + 0x68) as *mut *mut *const ()))(*v41);
        v38 = SUB168(v7._0_16_,0);
        (**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19);
        if (v38 != 0 && (CONCAT44(v77,v76) == 0x5066a64fdac6de77 && v19 == 0x37bf07915182558c as *mut *mut *mut *mut *mut u64)) {
          v47 = *((v37 + 0x38) as *mut u64);
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v31,v38);
          v90 = v38 + 0x1450;
          v89 = v47;
          if (v88 != 0x2 && (__RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNtNtNtBb_4iter8adapters10filter_map19filter_map_try_foldTNtCs6GMvA002GQE_4pane6PaneIdNtCsd3o7nXBhynO_6thread8ThreadIdRNtNtCsknDSj2gI8Pz_4gpui4view7AnyViewETB1O_B2g_INtNtNtB2R_3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEEuINtNtB9_12control_flow11ControlFlowB3o_ENCNvMs1_B47_B45_15subthread_views0NCINvNvNtNtNtBX_6traits8iterator8Iterator4find5checkB3o_NCNvB5U_30reconcile_active_subthread_tabs2_0E0E0INtB7_5FnMutTuB1N_EE8call_mutB49_(&mut v15,v23,v31), v17 != 0x2)) {
            v32 = v43;
            v64 = ((v109 as u64) >> 0x20) as u32;
            v63 = v109 as u32;
            v5 = v104;
            /* kuna: unstructured goto to label_100461470 */ panic!("kuna: unstructured goto to label_100461470");
          }
        }
        v41 = v43;
        v37 = v29;
      }
    }
    v32 = core::ptr::null_mut__;
    if v9._8_8_ == 0 {
// label_100461388:
      v41 = v71;
      v32 = core::ptr::null_mut__;
      if v70 != core::ptr::null_mut__ {
        v24 = v33;
        v23[0] = &mut v30;
        v42 = v70;
        if v70 != v71 {
          loop {
            v37 = v33[0];
            v43 = &mut v42[2];
            v7._0_16_ = (**((v42[1] + 0x68) as *mut *mut *const ()))(*v42);
            v38 = SUB168(v7._0_16_,0);
            (**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19);
            if (v38 != 0 && (CONCAT44(v77,v76) == 0x5066a64fdac6de77 && v19 == 0x37bf07915182558c as *mut *mut *mut *mut *mut u64)) {
              v47 = *((v37 + 0x38) as *mut u64);
              __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v34,v38);
              v93 = v38 + 0x1450;
              v92 = v47;
              if (v91 != 0x2 && (__RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNtNtNtBb_4iter8adapters10filter_map19filter_map_try_foldTNtCs6GMvA002GQE_4pane6PaneIdNtCsd3o7nXBhynO_6thread8ThreadIdRNtNtCsknDSj2gI8Pz_4gpui4view7AnyViewETB1O_B2g_INtNtNtB2R_3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEEuINtNtB9_12control_flow11ControlFlowB3o_ENCNvMs1_B47_B45_15subthread_views0NCINvNvNtNtNtBX_6traits8iterator8Iterator4find5checkB3o_NCNvB5U_30reconcile_active_subthread_tabs2_0E0E0INtB7_5FnMutTuB1N_EE8call_mutB49_(&mut v15,v23,v34), v17 != 0x2)) {
                v70 = v43;
                /* kuna: unstructured goto to label_100461460 */ panic!("kuna: unstructured goto to label_100461460");
              }
            }
            v42 = v43;
            if !(v43 != v41) {
              break;
            }
          }
          v37 = v9._8_8_;
          v70 = core::ptr::null_mut__;
          if v9._8_8_ != 0 {
            v14 = v68._0_8_;
            if *(v68._0_8_ as *mut *mut *const ()) != core::ptr::null_mut__ {
              (**(v68._0_8_ as *mut *mut *const ()))(v9._8_8_);
            }
            v38 = *((v14 as i64 + 8) as *mut i64);
            if v38 != 0 {
              v47 = *((v14 as i64 + 0x10) as *mut u64);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v38,v47); // crossjump-dupe
            }
          }
        }
      }
// label_100461638:
      if v51 == 2 {
        if (*((a0 + 0x3018) as *mut u8) == 0x2 && (*((a0 + 0x3441) as *mut u8) != b'\0')) {
          *((a0 + 0x3441) as *mut u8) = 0;
          v15 = 0xe as *mut *mut *mut *mut *mut u64;
          __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewE4emitNtBV_21NativeThreadViewEventEBX_(a2,&mut v15);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v45,*(&mut a2[1] as *mut u32),*((a2 as i64 + 0xc) as *mut u32));
        }
        /* kuna: unstructured goto to label_100461be4 */ panic!("kuna: unstructured goto to label_100461be4");
      }
      v7._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v3,v4);
      if (SUB168(v7._0_16_,0) == 0 || ((**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v15), CONCAT71(v100,v17) != -0x615ad39a98d3c5ba || v15 != 0x58e4a53c89d506e6 as *mut *mut *mut *mut *mut u64)) {
        /* kuna: unstructured goto to label_100461c3c */ panic!("kuna: unstructured goto to label_100461c3c");
      }
      __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane15subthread_views(&mut v9[8],SUB168(v7._0_16_,0));
      v9._0_8_ = v45 as u64;
      v25 = &mut v21 as *mut *mut *mut *mut *mut *mut u8;
      v30 = v9 as *mut *mut *mut *mut *mut u8;
      if v32 != core::ptr::null_mut__ {
        v24 = &mut v29;
        v23[0] = &mut v30;
        v41 = v32;
        v37 = v29;
        while v41 != v69 {
          v42 = &mut v41[2];
          v29 = v37;
          v7._0_16_ = (**((v41[1] + 0x68) as *mut *mut *const ()))(*v41);
          v38 = SUB168(v7._0_16_,0);
          (**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v16);
          if (v38 != 0 && (CONCAT44(v61,v60) == 0x5066a64fdac6de77 && CONCAT44(v59,v16) == 0x37bf07915182558c)) {
            v47 = *((v37 + 0x38) as *mut u64);
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v35,v38);
            v96 = v38 + 0x1450;
            v95 = v47;
            if (v94 != 0x2 && (__RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNtNtNtBb_4iter8adapters10filter_map19filter_map_try_foldTNtCs6GMvA002GQE_4pane6PaneIdNtCsd3o7nXBhynO_6thread8ThreadIdRNtNtCsknDSj2gI8Pz_4gpui4view7AnyViewETB1O_B2g_INtNtNtB2R_3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEEuINtNtB9_12control_flow11ControlFlowB3o_ENCNvMs1_B47_B45_15subthread_views0NCINvNvNtNtNtBX_6traits8iterator8Iterator4find5checkB3o_NCNvB5U_30reconcile_active_subthread_tabs2_0E0E0INtB7_5FnMutTuB1N_EE8call_mutB49_(&mut v15,v23,v35), v17 != 0x2)) {
              v32 = v42;
              v72 = CONCAT44(v26,v105);
              v73 = v106;
              v10._4_4_ = v108;
              v10._0_4_ = v107;
              v10._8_8_ = v109;
              v75._0_12_ = SUB1612(v10._0_16_,4);
              v74 = v107;
              v3 = v104;
              /* kuna: unstructured goto to label_100461934 */ panic!("kuna: unstructured goto to label_100461934");
            }
          }
          v41 = v42;
          v37 = v29;
        }
      }
      v32 = core::ptr::null_mut__;
      if v9._8_8_ != 0 { // branch-flip
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBa_6traits8iterator8Iteratorp4ItemRNtCs6GMvA002GQE_4pane8PaneLeafEL_ENCNvMsm_B2e_NtB2e_4Pane15subthread_views0EB1x_8try_folduNCINvNvMsg_NtB8_7flattenINtB3P_13FlattenCompatppE13iter_try_fold7flattenINtNtB8_10filter_map9FilterMapINtNtNtBc_5slice4iter4IterIBY_DNtB2e_8PaneItemEL_EENCNCB2M_00EuINtNtNtBc_3ops12control_flow11ControlFlowTNtB2e_6PaneIdNtCsd3o7nXBhynO_6thread8ThreadIdINtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEEENCINvNvXsi_B3P_B42_B1x_8try_fold7flattenB4O_uB6j_NCINvB4R_19filter_map_try_foldTB6Z_B7c_RNtNtB7P_4view7AnyViewEB6Y_uB6j_NCNvMs1_B8x_B8v_15subthread_views0NCINvNvB1x_4find5checkB6Y_NCNvBbC_30reconcile_active_subthread_tabs2_0E0E0E0E0B6j_EB8z_(&mut v15,&mut v9[8],&mut v30,&mut v32);
        v14 = v68._0_8_;
        if v17 == 0x2 {
          v47 = v9._8_8_;
          if v9._8_8_ != 0 {
            if *(v68._0_8_ as *mut *mut *const ()) != core::ptr::null_mut__ {
              (**(v68._0_8_ as *mut *mut *const ()))(v9._8_8_);
            }
            if *((v14 as i64 + 8) as *mut i64) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,*((v14 as i64 + 8) as *mut i64),*((v14 as i64 + 0x10) as *mut u64));
            }
          }
          v9._8_8_ = 0;
          /* kuna: unstructured goto to label_100461840 */ panic!("kuna: unstructured goto to label_100461840");
        }
// label_100461920:
        v72 = CONCAT44(v26,v105);
        v73 = v106;
        v11._4_4_ = v108;
        v11._0_4_ = v107;
        v11._8_8_ = v109;
        v75._0_12_ = SUB1612(v11._0_16_,4);
        v74 = v107;
        v3 = v104;
// label_100461934:
        v47 = v9._8_8_;
        if v9._8_8_ != 0 {
          v14 = v68._0_8_;
          if *(v68._0_8_ as *mut *mut *const ()) != core::ptr::null_mut__ {
            (**(v68._0_8_ as *mut *mut *const ()))(v9._8_8_);
          }
          if *((v14 as i64 + 8) as *mut i64) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,*((v14 as i64 + 8) as *mut i64),*((v14 as i64 + 0x10) as *mut u64));
          }
        }
        v60 = (v72 >> 0x20) as u32;
        v59 = v72 as u32;
        v61 = v73;
        v65 = SUB124(v75._0_12_,8);
        v64 = SUB124(v75._0_12_,4);
        v63 = SUB124(v75._0_12_,0);
        v62 = v74;
        v7._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v3,v72 & 0xffffffff);
        if (SUB168(v7._0_16_,0) == 0 || ((**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v15), CONCAT71(v100,v17) != 0x622b2340d1d71ebf || v15 != 0xa5e0f0e02782dd2e as *mut *mut *mut *mut *mut u64)) {
          /* kuna: unstructured goto to label_100461c60 */ panic!("kuna: unstructured goto to label_100461c60");
        }
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,SUB168(v7._0_16_,0) + 0x30d8);
        v7._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v9._0_4_,v9._4_4_);
        if (SUB168(v7._0_16_,0) == 0 || ((**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v24), v23[0] != 0xdcbb1c7e77147833 as *mut *mut *mut *mut *mut *mut u8 || v24 != 0x478b2f588ca61d1f as *mut i64)) {
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_thread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x17,0x109507858); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        __RNvXsk_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadViewNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(&mut v15,SUB168(v7._0_16_,0),v45);
        v39 = __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle16contains_focused(&mut v15,a1,v45);
        __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v15);
        if v39 & 1 != 0 { // branch-flip
          v37 = *(CONCAT71(v100,v17) as *mut i64);
          *(CONCAT71(v100,v17) as *mut i64) = v37 + -1;
          LORelease();
          if v37 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v17);
          }
          if *((a0 + 0x3441) as *mut u8) != 0x2 {
            *((a0 + 0x3441) as *mut u8) = 2;
            v15 = 0xe as *mut *mut *mut *mut *mut u64;
            __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewE4emitNtBV_21NativeThreadViewEventEBX_(a2,&mut v15);
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v45,*(&mut a2[1] as *mut u32),*((a2 as i64 + 0xc) as *mut u32));
          }
        }
        else {
          v37 = *(CONCAT71(v100,v17) as *mut i64);
          *(CONCAT71(v100,v17) as *mut i64) = v37 + -1;
          LORelease();
          if v37 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v17);
          }
        }
        v30 = CONCAT71(v30._1_7_,1) as *mut *mut *mut *mut *mut u8;
        v24 = (v24 as u64 & 0xffffffffffffff00) as *mut i64;
        v15 = &mut v30 as *mut *mut *mut *mut *mut u64;
        v100 = ((v9 as u64) >> 8) as [u8; 7];
        v17 = v9 as u8;
        v101 = &mut v24;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v45,v9,_thread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x17,&mut v15,0x10950c378);
        if v24 as u64 & 1 == 0 {
          /* kuna: unstructured goto to label_100461c30 */ panic!("kuna: unstructured goto to label_100461c30");
        }
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v9);
        if v9._8_8_ != -1 {
          v37 = *((v9._8_8_ + 8) as *mut i64);
          *((v9._8_8_ + 8) as *mut i64) = v37 + -1;
          LORelease();
          if v37 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._8_8_,0x50,8);
          }
        }
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
        v37 = CONCAT44(v61,v60);
        if v37 == -1 {
          /* kuna: unstructured goto to label_100461be4 */ panic!("kuna: unstructured goto to label_100461be4");
        }
        v38 = *((v37 + 8) as *mut i64);
        *((v37 + 8) as *mut i64) = v38 + -1;
        LORelease();
        if v38 != 1 {
          /* kuna: unstructured goto to label_100461be4 */ panic!("kuna: unstructured goto to label_100461be4");
        }
        DataMemoryBarrier(2,1);
        v38 = 0x50;
        v47 = 8;
      }
      else {
// label_100461840:
        v41 = v71;
        v32 = core::ptr::null_mut__;
        if v70 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100461be4 */ panic!("kuna: unstructured goto to label_100461be4");
        }
        v24 = v33;
        v23[0] = &mut v30;
        v42 = v70;
        if v70 == v71 {
          /* kuna: unstructured goto to label_100461be4 */ panic!("kuna: unstructured goto to label_100461be4");
        }
        loop {
          v37 = v33[0];
          v43 = &mut v42[2];
          v7._0_16_ = (**((v42[1] + 0x68) as *mut *mut *const ()))(*v42);
          v38 = SUB168(v7._0_16_,0);
          (**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v16);
          if (v38 != 0 && (CONCAT44(v61,v60) == 0x5066a64fdac6de77 && CONCAT44(v59,v16) == 0x37bf07915182558c)) {
            v47 = *((v37 + 0x38) as *mut u64);
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v36,v38);
            v99 = v38 + 0x1450;
            v98 = v47;
            if (v97 != 0x2 && (__RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNtNtNtBb_4iter8adapters10filter_map19filter_map_try_foldTNtCs6GMvA002GQE_4pane6PaneIdNtCsd3o7nXBhynO_6thread8ThreadIdRNtNtCsknDSj2gI8Pz_4gpui4view7AnyViewETB1O_B2g_INtNtNtB2R_3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEEuINtNtB9_12control_flow11ControlFlowB3o_ENCNvMs1_B47_B45_15subthread_views0NCINvNvNtNtNtBX_6traits8iterator8Iterator4find5checkB3o_NCNvB5U_30reconcile_active_subthread_tabs2_0E0E0INtB7_5FnMutTuB1N_EE8call_mutB49_(&mut v15,v23,v36), v17 != 0x2)) {
              v70 = v43;
              /* kuna: unstructured goto to label_100461920 */ panic!("kuna: unstructured goto to label_100461920");
            }
          }
          v42 = v43;
          if !(v43 != v41) {
            break;
          }
        }
        v37 = v9._8_8_;
        v70 = core::ptr::null_mut__;
        if v9._8_8_ == 0 {
          /* kuna: unstructured goto to label_100461be4 */ panic!("kuna: unstructured goto to label_100461be4");
        }
        v14 = v68._0_8_;
        if *(v68._0_8_ as *mut *mut *const ()) != core::ptr::null_mut__ {
          (**(v68._0_8_ as *mut *mut *const ()))(v9._8_8_);
        }
        v38 = *((v14 as i64 + 8) as *mut i64);
        if v38 == 0 {
          /* kuna: unstructured goto to label_100461be4 */ panic!("kuna: unstructured goto to label_100461be4");
        }
        v47 = *((v14 as i64 + 0x10) as *mut u64);
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v38,v47);
// label_100461be4:
      v101 = CONCAT71(v52,v51) as u64;
      v102 = CONCAT71(v54,v53) as u64;
      v8[8] = v55;
      v8._0_8_ = v102 as u64;
      v8._9_4_ = v56;
      v8._13_3_ = v57;
      v100 = ((v21 as u64) >> 8) as [u8; 7];
      v17 = v21 as u8;
      v103 = SUB168(v8._0_16_,8);
      v20._0_16_ = v58._0_16_;
      v15 = 0xf as *mut *mut *mut *mut *mut u64;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewE4emitNtBV_21NativeThreadViewEventEBX_(a2,&mut v15);
      return;
    }
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBa_6traits8iterator8Iteratorp4ItemRNtCs6GMvA002GQE_4pane8PaneLeafEL_ENCNvMsm_B2e_NtB2e_4Pane15subthread_views0EB1x_8try_folduNCINvNvMsg_NtB8_7flattenINtB3P_13FlattenCompatppE13iter_try_fold7flattenINtNtB8_10filter_map9FilterMapINtNtNtBc_5slice4iter4IterIBY_DNtB2e_8PaneItemEL_EENCNCB2M_00EuINtNtNtBc_3ops12control_flow11ControlFlowTNtB2e_6PaneIdNtCsd3o7nXBhynO_6thread8ThreadIdINtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEEENCINvNvXsi_B3P_B42_B1x_8try_fold7flattenB4O_uB6j_NCINvB4R_19filter_map_try_foldTB6Z_B7c_RNtNtB7P_4view7AnyViewEB6Y_uB6j_NCNvMs1_B8x_B8v_15subthread_views0NCINvNvB1x_4find5checkB6Y_NCNvBbC_30reconcile_active_subthread_tabs_0E0E0E0E0B6j_EB8z_(&mut v15,&mut v9[8],&mut v30,&mut v32);
    v14 = v68._0_8_;
    if v17 == 0x2 {
      v47 = v9._8_8_;
      if v9._8_8_ != 0 {
        if *(v68._0_8_ as *mut *mut *const ()) != core::ptr::null_mut__ {
          (**(v68._0_8_ as *mut *mut *const ()))(v9._8_8_);
        }
        if *((v14 as i64 + 8) as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,*((v14 as i64 + 8) as *mut i64),*((v14 as i64 + 0x10) as *mut u64));
        }
      }
      v9._8_8_ = 0;
      /* kuna: unstructured goto to label_100461388 */ panic!("kuna: unstructured goto to label_100461388");
    }
// label_100461460:
    v64 = ((v109 as u64) >> 0x20) as u32;
    v63 = v109 as u32;
    v5 = v104;
// label_100461470:
    v19 = CONCAT44(v26,v105) as *mut *mut *mut *mut *mut u8;
    v76 = v106;
    v79 = v64;
    v78 = CONCAT44(v63,v108);
    v77 = v107;
    v47 = v9._8_8_;
    if v9._8_8_ != 0 {
      v14 = v68._0_8_;
      if *(v68._0_8_ as *mut *mut *const ()) != core::ptr::null_mut__ {
        (**(v68._0_8_ as *mut *mut *const ()))(v9._8_8_);
      }
      if *((v14 as i64 + 8) as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,*((v14 as i64 + 8) as *mut i64),*((v14 as i64 + 0x10) as *mut u64));
      }
    }
    v60 = ((v19 as u64) >> 0x20) as u32;
    v59 = SUB84(v19,0);
    v61 = v76;
    v65 = v79;
    v64 = ((v78 as u64) >> 0x20) as u32;
    v63 = v78 as u32;
    v62 = v77;
    v16 = v5;
    v7._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v5,v19 as u64 & 0xffffffff);
    if (SUB168(v7._0_16_,0) != 0 && ((**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v15), CONCAT71(v100,v17) == 0x622b2340d1d71ebf && v15 == 0xa5e0f0e02782dd2e as *mut *mut *mut *mut *mut u64)) {
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,SUB168(v7._0_16_,0) + 0x30d8);
      v9[8] = v17;
      v9._0_8_ = v15 as u64;
      v9._9_7_ = v100;
      v32 = v102;
      v68._0_8_ = v101 as [u8; 8];
      v30 = CONCAT71(v30._1_7_,1) as *mut *mut *mut *mut *mut u8;
      v24 = (v24 as u64 & 0xffffffffffffff00) as *mut i64;
      v15 = &mut v30 as *mut *mut *mut *mut *mut u64;
      v100 = ((v9 as u64) >> 8) as [u8; 7];
      v17 = v9 as u8;
      v101 = &mut v24;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v45,v9,_thread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x17,&mut v15,0x10950c350);
      if v24 as u64 & 1 != 0 {
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v9);
        if v9._8_8_ != -1 {
          v37 = *((v9._8_8_ + 8) as *mut i64);
          *((v9._8_8_ + 8) as *mut i64) = v37 + -1;
          LORelease();
          if v37 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._8_8_,0x50,8);
          }
        }
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
        v37 = CONCAT44(v61,v60);
        if v37 != -1 {
          v38 = *((v37 + 8) as *mut i64);
          *((v37 + 8) as *mut i64) = v38 + -1;
          LORelease();
          if v38 != 1 {
            /* kuna: unstructured goto to label_100461638 */ panic!("kuna: unstructured goto to label_100461638");
          }
          DataMemoryBarrier(2,1);
          v38 = 0x50;
          v47 = 8;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v38,v47);
        }
        /* kuna: unstructured goto to label_100461638 */ panic!("kuna: unstructured goto to label_100461638");
      }
// label_100461c30:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10950a9e8);
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,0x109507858); // crossjump-dupe
    }
  }
  else {
// label_100461c3c:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,0x109507858);
  }
// label_100461c60:
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x2f,0x109507858);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_thread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x17,0x109507858);
}