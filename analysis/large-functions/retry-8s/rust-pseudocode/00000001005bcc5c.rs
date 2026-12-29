// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1005bcc5c; symbol: __RNvMs1_NtNtCs8hsSsqM5tuH_9delta_app3app12user_sessionNtB5_11UserSession11start_tasks

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtNtCs8hsSsqM5tuH_9delta_app3app12user_sessionNtB5_11UserSession11start_tasks(mut a0: *mut u32, mut a1: *mut i64)
{
  let mut v1: i64; // x10
  let mut v2: bool; // tmp
  let mut v3: u8; // stack - 0x29f | w0
  let mut v4: u64; // tmp
  let mut v5: [u8; 16]; // q0 | stack - 0x3ee | stack - 0x3f0
  let mut v6: [u8; 16]; // q0 | stack - 0x320 | stack - 0x328 | stack - 0x420
  let mut v7: [u8; 16]; // q0 | stack - 0x304 | stack - 0x308 | stack - 0x30c | stack - 0x310 | stack - 0x490
  let mut v8: [u8; 16]; // q0 | stack - 0x304 | stack - 0x308 | stack - 0x30c | stack - 0x310 | stack - 0x4ac | stack - 0x4b0
  let mut v9: u64; // stack - 0xb8 | x23 | x24
  let mut v10: [u8; 16]; // q1 | stack - 0x2fc | stack - 0x300 | stack - 0x480
  let mut v11: [u8; 16]; // q0 | q1 | q2 | stack - 0x2fc | stack - 0x300 | stack - 0x3b0 | stack - 0xb0 | x24
  let mut v12: [u8; 16]; // q1 | stack - 0x2fc | stack - 0x300
  let mut v13: [u8; 16]; // q0 | q1 | ram 0x10774e840 | ram 0x107750008 | stack - 0x108 | stack - 0x320 | stack - 0x4c0 | stack - 0x4e0 | x1:x0
  let mut v14: u64; // stack - 0xb0 | x24
  let mut v15: u32; // stack - 0x120
  let mut v16: [u8; 16]; // d1 | q0 | q1 | stack - 0x310 | stack - 0x3c0 | stack - 0xc0 | w22 | w26 | w8 | x0 | x1 | x23 | x26
  let mut v17: u32; // stack - 0x30c | stack - 0x310 | stack - 0x4ac | stack - 0x4b0 | stack - 0xc0 | w8
  let mut v18: [u8; 16]; // d1 | q0 | q1 | stack - 0x11c | stack - 0x120 | stack - 0xd8 | stack - 0xdc | stack - 0xe0 | w22 | w24 | x23 | x24 | x8
  let mut v19: *mut u32; // stack - 0x118 | x22 | x23 | x26 | x8
  let mut v20: u32; // stack - 0x4b0 | w1
  let mut v21: u64; // stack - 0x3f9 | stack - 0x400
  let mut v22: i64; // stack - 0x470 | x8
  let mut v23: [u8; 16]; // q1 | stack - 0x458
  let mut v24: u32; // stack - 0x330 | w0 | w24
  let mut v25: [u8; 24]; // stack - 0x438
  let mut v26: [u8; 31]; // stack - 0xa0
  let mut v27: u16; // stack - 0x3f0
  let mut v28: *mut i64; // stack - 0x2c8 | x8
  let mut v29: *mut i64; // stack - 0x2d8 | x22 | x8
  let mut v30: *mut i64; // stack - 0x2f8 | x8
  let mut v31: u32; // stack - 0x308
  let mut v32: *mut i64; // d0 | stack - 0x398
  let mut v33: i64; // d0 | stack - 0x3d0
  let mut v34: [u8; 17]; // stack - 0x81
  let mut v35: *mut u64; // x0 | x21 | x23 | x8 | x9
  let mut v36: *mut [u8; 16]; // x0 | x26
  let mut v37: *mut [u8; 16]; // stack - 0x4f8 | x0
  let mut v38: *mut *mut i64; // x0 | x25
  let mut v39: u64; // x1
  let mut v40: u64; // x1
  let mut v41: *mut i64; // stack - 0x2b0 | x1
  let mut v42: u64; // x1
  let mut v43: u64; // x1
  let mut v44: u64; // x1
  let mut v45: u64; // x1
  let mut v46: u64; // x1
  let mut v47: *mut *mut i64; // x1 | x25
  let mut v48: *mut i64; // stack - 0x2a8 | x2
  let mut v49: *mut i64; // stack - 0x2d0 | x3
  let mut v50: i64; // tmp_ldxn | x1 | x10 | x12 | x22 | x8 | x9
  let mut v51: u64; // x9
  let mut v52: *mut i64; // stack - 0x2e8 | x11 | x23 | x8
  let mut v53: u64; // x0 | x11 | x22 | x26 | x8 | x9
  let mut v54: *mut i64; // stack - 0x2e0 | x1 | x12
  let mut v55: *mut i64; // stack - 0x310 | x10 | x13
  let mut v56: i64; // x12 | x13 | x9
  let mut v57: *mut i64; // d8 | q0 | stack - 0x2c8 | stack - 0x2d8 | stack - 0x308 | stack - 0x310 | x0 | x14 | x22 | x23 | x8 | x9
  let mut v58: *mut i64; // x15
  let mut v59: *mut i64; // stack - 0x300 | x15
  let mut v60: *mut i64; // stack - 0x2c0 | x16
  let mut v61: *mut i64; // stack - 0x2b8 | x17
  let mut v62: i64; // stack - 0x120 | stack - 0x4e8 | x21
  let mut v63: u8; // stack - 0x2a0 | stack - 0xbf | w22 | w9
  let mut v64: *mut i64; // stack - 0x2f0 | x0 | x10 | x22 | x24 | x8
  let mut v65: u64; // stack - 0x4c8 | stack - 0xc0 | x0 | x1 | x12 | x22 | x26 | x8 | x9
  let mut v66: *mut u32; // stack - 0x118 | x22 | x23
  let mut v67: i64; // x1 | x23
  let mut v68: u64; // stack - 0x120 | stack - 0x468 | stack - 0xb8 | stack - 0xd8 | x0 | x23 | x24
  let mut v69: u32; // stack - 0x120 | stack - 0xe0 | w10 | w24
  let mut v70: i64; // d0 | stack - 0x120 | stack - 0x328 | stack - 0xb8 | stack - 0xd8 | tmp_ldxn | x0 | x1 | x11 | x12 | x13 | x14 | x15 | x16 | x17 | x2 | x22 | x23 | x24 | x25 | x26 | x27 | x3 | x4 | x8 | x9
  let mut v71: *mut *mut i64; // x0 | x1 | x25
  let mut v72: *mut *mut i64; // x0 | x1 | x25
  let mut v73: u64; // stack - 0xc0 | x0 | x1 | x26
  let mut v74: *mut u32; // stack - 0x120 | x27
  let mut v75: *mut u32; // x28
  let mut v76: i64; // xzr
  let mut v77: u64; // d0 | stack - 0x108 | x1 | x22
  let mut v78: [u8; 16]; // d0 | q0
  let mut v79: [u8; 16]; // d0 | q0
  let mut v80: [u8; 16]; // d0 | q0
  let mut v81: [u8; 16]; // d2 | q2 | x1:x0
  let mut v82: *mut i64; // d0 | stack - 0x4e0
  let mut v83: *mut i64; // q0 | stack - 0x4d8
  let mut v84: u32; // stack - 0x4ac | w2
  let mut v85: u64; // stack - 0x4a8
  let mut v86: [u8; 16]; // q1 | stack - 0x300 | stack - 0x4a0
  let mut v87: u64; // stack - 0x468 | stack - 0xb8 | stack - 0xd8 | x0 | x23 | x24
  let mut v88: [u8; 16]; // q2 | stack - 0x448
  let mut v89: i64; // stack - 0x318 | stack - 0x410 | x8 | x9
  let mut v90: [u8; 7]; // stack - 0x3f8
  let mut v91: [u8; 14]; // stack - 0x3ee
  let mut v92: [u8; 6]; // stack - 0x3e0
  let mut v93: u16; // stack - 0x3da
  let mut v94: [u8; 6]; // stack - 0x3d8
  let mut v95: i64; // q0 | stack - 0x3c8
  let mut v96: [u8; 16]; // q0 | stack - 0x3c0 | stack - 0x490
  let mut v97: [u8; 16]; // q1 | stack - 0x3b0 | stack - 0x480
  let mut v98: *mut i64; // q0 | stack - 0x390
  let mut v99: *mut i64; // d0 | stack - 0x388
  let mut v100: *mut i64; // q0 | stack - 0x380
  let mut v101: [u8; 16]; // q0 | stack - 0x378
  let mut v102: *mut i64; // d0 | stack - 0x368
  let mut v103: *mut i64; // q0 | stack - 0x360
  let mut v104: *mut i64; // d0 | stack - 0x358
  let mut v105: *mut i64; // q0 | stack - 0x350
  let mut v106: *mut i64; // d0 | stack - 0x348
  let mut v107: *mut i64; // q0 | stack - 0x340
  let mut v108: *mut i64; // stack - 0x338 | x8
  let mut v109: u32; // stack - 0x32c | w23
  let mut v110: i64; // stack - 0x328 | x8
  let mut v111: u64; // stack - 0x320
  let mut v112: i64; // stack - 0x318 | x8
  let mut v113: u32; // stack - 0x304
  let mut v114: u32; // stack - 0x300
  let mut v115: u32; // stack - 0x2fc
  let mut v116: *mut i64; // stack - 0x2f0 | x10
  let mut v117: *mut i64; // stack - 0x2e8 | w8 | x11
  let mut v118: *mut i64; // stack - 0x2e0 | w8 | x12
  let mut v119: *mut i64; // stack - 0x2d0 | x3
  let mut v120: *mut i64; // stack - 0x2c0 | x16
  let mut v121: *mut i64; // stack - 0x2b8 | w8 | x17
  let mut v122: *mut i64; // stack - 0x2b0 | x1
  let mut v123: *mut i64; // stack - 0x2a8 | x2
  let mut v124: u8; // stack - 0x2a0 | w9
  let mut v125: u8; // stack - 0x29f | w0
  let mut v126: u32; // stack - 0x11c
  let mut v127: [u8; 16]; // d0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0xd0 | x0 | x8
  let mut v128: u64; // d1 | stack - 0x100 | stack - 0xc0 | stack - 0xe0
  let mut v129: u64; // q1 | stack - 0xb8 | stack - 0xd8 | stack - 0xf8
  let mut v130: [u8; 16]; // q2 | stack - 0xb0 | stack - 0xd0 | stack - 0xf0
  let mut v131: [u8; 16]; // q0 | q1 | q2 | ram 0x107750008 | stack - 0x110 | stack - 0x4c0 | stack - 0xd0 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u64;
  if v35 != core::ptr::null_mut__ { // branch-flip
    v13._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtNtCs8hsSsqM5tuH_9delta_app3app12user_session11UserSessionE7observeNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionNCNvMs1_BV_BT_11start_taskss5_0EBZ_(a1,&mut a0[0x48]);
    v67 = SUB168(v13._0_16_,8);
    v81._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtNtCs8hsSsqM5tuH_9delta_app3app12user_session11UserSessionE9subscribeNtNtCsf6Ugp14WWaS_9delta_app9workspace9WorkspaceNtB25_14WorkspaceEventNCNvMs1_BV_BT_11start_taskss6_0EBZ_(a1,&mut a0[0x38]);
    *v35 = SUB168(v13._0_16_,0);
    v35[1] = v67;
    v35[2] = SUB168(v81._0_16_,0);
    v35[3] = SUB168(v81._0_16_,8);
    v70 = *(&mut a0[0x7a] as *mut i64);
    if v70 != 0 {
      v64 = *(&mut a0[0x78] as *mut *mut i64);
      loop {
        __RNvXs1_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12SubscriptionNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v64);
        v67 = *v64;
        if v67 != 0 {
          v71 = v64[1] as *mut *mut i64;
          if *v71 as *mut *const () != core::ptr::null_mut__ {
            (*(*v71 as *mut *const ()))(v67);
          }
          if v71[1] != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v71[1],v71[2]);
          }
        }
        v64 = &mut v64[2];
        v70 -= 1;
        if !(v70 != 0) {
          break;
        }
      }
    }
    if *(&mut a0[0x76] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a0[0x78] as *mut i64),*(&mut a0[0x76] as *mut i64) << 4,8);
    }
    a0[0x76] = 2;
    a0[0x77] = 0;
    *(&mut a0[0x78] as *mut *mut u64) = v35;
    a0[0x7a] = 2;
    a0[0x7b] = 0;
    __RNvMs1_NtNtCs8hsSsqM5tuH_9delta_app3app12user_sessionNtB5_11UserSession23sync_authenticated_user(a0,a1);
    __RNvMs1_NtNtCs8hsSsqM5tuH_9delta_app3app12user_sessionNtB5_11UserSession28sync_repository_organization(a0,a1);
    if *(&mut a0[0x96] as *mut u8) & 1 != 0 { // branch-flip
      if *a0 & 1 != 0 { // branch-flip
        v16._0_16_ = *(&mut a0[4] as *mut [u8; 16]);
        v126 = 0;
        v15 = 0;
        v19 = 0x1 as *mut u32;
        v13._8_8_ = 0;
        v13._0_8_ = v127._8_8_;
        v127._0_16_ = v13._0_16_ << 0x40;
        v115 = 0;
        v114 = 0x60000020;
        v17._4_4_ = ((&mut v15 as u64) >> 0x20) as u32;
        v17._0_4_ = &mut v15 as u32;
        v113 = 1;
        v31 = 0x95234c0;
        if __RNvXs4_Csa65VZgGohNJ_7user_idNtB5_6UserIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v16,&mut v17) != 0 {
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyInvitedWorktreeLabelInvalidEmailInsufficientPermissionsAlreadyInvitedAlreadyMemberDeltaDisconnectedoverflow_when_adding_durationsglobal_rulesPersonal_AGENTS_mdRules_that_apply_to_every_thread_on_this_machine__Delta_re_reads_the_file_at_the_start_of_each_turn_and_places_it_before_project_rules__project_rules_win_on_conflict_open_global_rules_in_zedOpen_in_Zededit_global_rules_with_deltaEdit_with_Deltaprepare_script_agents_prepareA_fast_repository_script_that_configures_every_managed_checkout_Delta_creates_create_prepare_script_with_deltaCreate_with_Delta_Ready__polled_after_completionpolled_MutexLockFuture_after_completiondelta::SignInAbsPathBufcannot_clone__Sender_____too_many_outstanding_sendersfailed_to_write_whole_bufferhttps___delta_dev_download_,0x37,v34,0x1095232a0,s_109524170);
// label_1005be264:
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readdelta_app::DeltaWindow_,4,_delta_app::idle_subagent_checkouts::IdleSubagentCheckouts_,0x39,0x109519f30);
// label_1005be288:
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readdelta_app::DeltaWindow_,4,_delta_app::workspace::Workspace_,0x1f,0x109519f30);
// label_1005be2ac:
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readdelta_app::DeltaWindow_,4,_delta_app::repository_store::RepositoryStoredelta_app::workspace::Workspace_,0x2c,0x109519f30);
// label_1005be2d0:
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readdelta_app::DeltaWindow_,4,_thread::actor_cache::ActorCache_,0x1f,0x109519f30);
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10774caaa,0x34,0x1095169b0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v18._4_4_ = v126;
        v18._0_4_ = v15;
        v18._8_8_ = v19 as u64;
        v131._0_8_ = v127._0_8_;
      }
      else {
        v18._0_8_ = 0xffffffffffffffff;
      }
      v70 = **(&mut a0[0x50] as *mut *mut i64);
      **(&mut a0[0x50] as *mut *mut i64) = v70 + 1;
      if v70 < 0 {
        (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v62 = *a1;
      __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings5start(v16,v18,*(&mut a0[0x50] as *mut i64),*(&mut a0[0x52] as *mut i64),v62);
      v77 = v40;
      if *(a0 as *mut i64) == 0 && *(&mut a0[2] as *mut i64) == 0 {
// label_1005bd014:
        v70 = v16._8_8_;
        /* kuna: unstructured goto to label_1005bd01c */ panic!("kuna: unstructured goto to label_1005bd01c");
      }
      v50 = *((*(&mut a0[0x82] as *mut i64) + 0x10) as *mut i64);
      v63 = *((v50 + 0x5d8) as *mut u8);
      v64 = *((v50 + 0x588) as *mut *mut i64);
      v70 = *v64;
      *v64 = v70 + 1;
      if v70 < 0 {
        (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
        return;
      }
      v52 = *((v50 + 0x590) as *mut *mut i64);
      v70 = v52[0x54];
      v52[0x54] = v70 + 1;
      if v70 <= -1 {
// label_1005bd194:
        __RNvNtCs82bWklYMk3w_3std7process5abort();
        /* kuna: unstructured goto to label_1005bd198 */ panic!("kuna: unstructured goto to label_1005bd198");
      }
      v70 = *v52;
      *v52 = v70 + 1;
      if v70 < 0 {
        (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
        return;
      }
      v54 = *((v50 + 0x598) as *mut *mut i64);
      v57 = 0x1 as *mut i64;
      v70 = v54[0x55];
      v54[0x55] = v70 + 1;
      if v70 <= -1 {
        /* kuna: unstructured goto to label_1005bd194 */ panic!("kuna: unstructured goto to label_1005bd194");
      }
      v70 = *v54;
      *v54 = v70 + 1;
      if v70 < 0 {
        (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
        return;
      }
      v55 = *((v50 + 0x568) as *mut *mut i64);
      if v55 != core::ptr::null_mut__ {
        v70 = *v55;
        *v55 = v70 + 1;
        if v70 < 0 {
          (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
          return;
        }
        v57 = *((v50 + 0x570) as *mut *mut i64);
        v70 = v57[0x54];
        v57[0x54] = v70 + 1;
        if 0 <= v70 {
          v70 = *v57;
          *v57 = v70 + 1;
          if v70 < 0 {
            (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
            return;
          }
          v59 = *((v50 + 0x578) as *mut *mut i64);
          v70 = v59[0x55];
          v59[0x55] = v70 + 1;
          if 0 <= v70 {
            v70 = *v59;
            *v59 = v70 + 1;
            if v70 < 0 {
              (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
              return;
            }
            v60 = *((v50 + 0x5b8) as *mut *mut i64);
            v70 = *v60;
            *v60 = v70 + 1;
            /* kuna: unstructured goto to label_1005bcef0 */ panic!("kuna: unstructured goto to label_1005bcef0");
          }
        }
        /* kuna: unstructured goto to label_1005bd194 */ panic!("kuna: unstructured goto to label_1005bd194");
      }
      v60 = *((v50 + 0x5b8) as *mut *mut i64);
      v70 = *v60;
      *v60 = v70 + 1;
      v59 = v58;
// label_1005bcef0:
      if v70 < 0 {
        (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
        return;
      }
      v3 = *((v50 + 0x5d9) as *mut u8);
      v61 = *((v50 + 0x5c0) as *mut *mut i64);
      v70 = *v61;
      *v61 = v70 + 1;
      if v70 < 0 {
        (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
        return;
      }
      v41 = *((v50 + 0x5c8) as *mut *mut i64);
      v70 = v41[0x54];
      v41[0x54] = v70 + 1;
      if v70 <= -1 {
        /* kuna: unstructured goto to label_1005bd194 */ panic!("kuna: unstructured goto to label_1005bd194");
      }
      v70 = *v41;
      *v41 = v70 + 1;
      if v70 < 0 {
        (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
        return;
      }
      v48 = *((v50 + 0x5d0) as *mut *mut i64);
      v70 = v48[0x54];
      v48[0x54] = v70 + 1;
      if v70 <= -1 {
        /* kuna: unstructured goto to label_1005bd194 */ panic!("kuna: unstructured goto to label_1005bd194");
      }
      v70 = *v48;
      *v48 = v70 + 1;
      if v70 < 0 {
        (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
        return;
      }
      v49 = *((v50 + 0x5a8) as *mut *mut i64);
      v70 = *v49;
      *v49 = v70 + 1;
      if v70 < 0 {
        (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
        return;
      }
      v28 = *((v50 + 0x5b0) as *mut *mut i64);
      v29 = core::ptr::null_mut__;
      v17._4_4_ = ((v55 as u64) >> 0x20) as u32;
      v17._0_4_ = v55 as u32;
      v113 = ((v57 as u64) >> 0x20) as u32;
      v31 = SUB84(v57,0);
      v115 = ((v59 as u64) >> 0x20) as u32;
      v114 = SUB84(v59,0);
      v30 = core::ptr::null_mut__;
      v116 = v64;
      v117 = v52;
      v118 = v54;
      v119 = v49;
      v120 = v60;
      v121 = v61;
      v122 = v41;
      v123 = v48;
      v124 = v63;
      v125 = v3;
      v13._0_16_ = __RNvNtCsf6Ugp14WWaS_9delta_app20credentials_provider6global();
      __RNvNtNtCsf6Ugp14WWaS_9delta_app15model_providers18settings_migration26migrate_desktop_model_keys(&mut v15,&mut v17,SUB168(v13._0_16_,0),SUB168(v13._0_16_,8),v62);
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(&mut v15);
      v77 = v42;
      if *a0 & 1 == 0 {
        /* kuna: unstructured goto to label_1005bd014 */ panic!("kuna: unstructured goto to label_1005bd014");
      }
      v70 = *(&mut a0[4] as *mut i64);
      v50 = *(&mut a0[6] as *mut i64);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,&mut a0[0x48]);
      v113 = SUB164(v16._0_16_,0xc);
      v31 = SUB164(v16._0_16_,8);
      v17._4_4_ = SUB164(v16._0_16_,4);
      v17._0_4_ = SUB164(v16._0_16_,0);
      v30 = SUB168(v11._0_16_,8);
      v115 = SUB164(v11._0_16_,4);
      v114 = SUB164(v11._0_16_,0);
      __RNvMs7_NtCsf6Ugp14WWaS_9delta_app13cloud_sessionNtB5_12CloudSession19start_settings_sync(v18,&mut v15,v70,v50,&mut v17,v62);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(&mut a0[0x2c]);
      *(&mut a0[0x2c] as *mut [u8; 16]) = v18._0_16_;
      v77 = v43;
    }
    else {
      __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings12start_memory(&mut v17,*a1);
      v70 = CONCAT44(v113,v31);
      v77 = v39;
// label_1005bd01c:
      if v70 != -1 {
        v50 = *((v70 + 8) as *mut i64);
        *((v70 + 8) as *mut i64) = v50 + -1;
        LORelease();
        if v50 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,0x50,8);
          v77 = v44;
        }
      }
    }
    v74 = &mut v15;
    v62 = *a1;
    if *((v62 + 0x408) as *mut i64) != 0 {
      v70 = 0;
      v51 = *((v62 + 0x3f8) as *mut u64);
      v50 = *((v62 + 0x3f0) as *mut i64);
      v13._0_16_ = ZEXT816(0x6464646464646464);
      v67 = 0x113603be14d2715f;
      v53 = v51 & 0xc8e34b7b0e18f0f8;
      v81._0_8_ = *((v50 + v53) as *mut u64);
      v81._8_8_ = 0;
      v65 = CONCAT17(-((v81._0_8_ >> 0x38) as u8 == SUB161(v13._0_16_,7)),CONCAT16(-((v81._0_8_ >> 0x30) as u8 == SUB161(v13._0_16_,6)),CONCAT15(-((v81._0_8_ >> 0x28) as u8 == SUB161(v13._0_16_,5)),CONCAT14(-((v81._0_8_ >> 0x20) as u8 == SUB161(v13._0_16_,4)),CONCAT13(-((v81._0_8_ >> 0x18) as u8 == SUB161(v13._0_16_,3)),CONCAT12(-((v81._0_8_ >> 0x10) as u8 == SUB161(v13._0_16_,2)),CONCAT11(-((v81._0_8_ >> 8) as u8 == SUB161(v13._0_16_,1)),-(v81._0_8_ as u8 == SUB161(v13._0_16_,0))))))))) & 0x8080808080808080;
      loop {
        if v65 != 0 {
          v4 = (v65 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v65 >> 7 & 0xff00ff00ff00ff) << 8;
          v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
          v56 = v50 + (v53 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v51) * -0x20;
          if !(*((v56 + -0x18) as *mut i64) == -0x371cb484f1e70f08 && *((v56 + -0x20) as *mut i64) == 0x113603be14d2715f) {
            v65 = v65 - 1 & v65;
            continue;
          }
          (**((*((v56 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v17,*((v56 + -0x10) as *mut u64));
          if !(CONCAT44(v113,v31) == -0x371cb484f1e70f08 && CONCAT44(v17._4_4_,v17 as u32) == 0x113603be14d2715f) {
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10955cd50);
            /* kuna: unstructured goto to label_1005bd194 */ panic!("kuna: unstructured goto to label_1005bd194");
          }
// label_1005bd340:
          v65 = **(&mut a0[0x82] as *mut *mut u64);
          **(&mut a0[0x82] as *mut *mut u64) = v65 + 1;
          if 0xffffffffffffffff <= v65 {
            (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
            return;
          }
          __RNvMs_NtCs8hsSsqM5tuH_9delta_app23idle_subagent_checkoutsNtB4_21IdleSubagentCheckouts16register_session(&mut v20,*(&mut a0[0x82] as *mut i64),&mut a0[0x38],*((a0 as i64 + 0x25a) as *mut u8),v62);
          v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v62 + 0x28,v20,v84);
          v70 = SUB168(v13._0_16_,0);
          if (v70 == 0 || ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v17), CONCAT44(v113,v31) != 0x3b8afd60f1f18a82 || CONCAT44(v17._4_4_,v17 as u32) != 0x6a5fcf73d5941081)) {
            /* kuna: unstructured goto to label_1005be264 */ panic!("kuna: unstructured goto to label_1005be264");
          }
          v65 = **((v70 + 0x30) as *mut *mut u64);
          **((v70 + 0x30) as *mut *mut u64) = v65 + 1;
          if 0xffffffffffffffff <= v65 {
            (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
            return;
          }
          v71 = *((v70 + 0x30) as *mut *mut *mut i64);
          v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v62 + 0x28,a0[0x38],a0[0x39]);
          if (SUB168(v13._0_16_,0) == 0 || ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v17), CONCAT44(v113,v31) != 0xc9d60661509f9b0 || CONCAT44(v17._4_4_,v17 as u32) != -0x7d03343d044ebdfb)) {
            /* kuna: unstructured goto to label_1005be288 */ panic!("kuna: unstructured goto to label_1005be288");
          }
          v75 = &mut v21 as *mut u32;
          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v17,SUB168(v13._0_16_,0) + 0x570);
          v7._4_4_ = v17._4_4_;
          v7._0_4_ = v17 as u32;
          v7._8_4_ = v31;
          v7._12_4_ = v113;
          v10._4_4_ = v115;
          v10._0_4_ = v114;
          v10._8_8_ = v30 as u64;
          if *(&mut a0[0x10] as *mut i64) != -1 { // branch-flip
            v13._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath6parent(*(&mut a0[0x12] as *mut i64),*(&mut a0[0x14] as *mut i64));
            if SUB168(v13._0_16_,0) == 0 {
              /* kuna: unstructured goto to label_1005be208 */ panic!("kuna: unstructured goto to label_1005be208");
            }
            __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v22,SUB168(v13._0_16_,0),SUB168(v13._0_16_,8),0x107764710,0xd);
          }
          else {
            __RNvNtCs82bWklYMk3w_3std3env8temp_dir(&mut v17);
            v77 = CONCAT44(v113,v31);
            v9 = CONCAT44(v115,v114);
            v24 = __RNvNtCs82bWklYMk3w_3std7process2id();
            v18._8_8_ = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt as u64;
            v18._0_8_ = &mut v24 as u64;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v15,0x109351e1c,v18);
            v66 = v19;
            __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v16,v77,v9,v19,v127._0_8_);
            if CONCAT44(v126,v15) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,CONCAT44(v126,v15),1);
            }
            v9 = v16._8_8_;
            v14 = v11._0_8_;
            __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(v18,v16._8_8_,v11._0_8_);
            v73 = v16._0_8_;
            if v18._0_8_ == 0 {
              v68 = v18._8_8_;
              if v16._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v16._0_8_,1);
              }
// label_1005bd770:
              v22 = -1;
              v87 = v68;
              if CONCAT44(v17._4_4_,v17 as u32) == 0 {
                /* kuna: unstructured goto to label_1005bd78c */ panic!("kuna: unstructured goto to label_1005bd78c");
              }
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,CONCAT44(v17._4_4_,v17 as u32),1);
              /* kuna: unstructured goto to label_1005bd78c */ panic!("kuna: unstructured goto to label_1005bd78c");
            }
            v68 = v9;
            if v16._0_8_ == 0xffffffffffffffff {
              /* kuna: unstructured goto to label_1005bd770 */ panic!("kuna: unstructured goto to label_1005bd770");
            }
            __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v22,v9,v14,0x107764710,0xd);
            if v73 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v73,1);
            }
            if CONCAT44(v17._4_4_,v17 as u32) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,CONCAT44(v17._4_4_,v17 as u32),1);
            }
          }
          if v22 == -1 {
            v68 = v87;
            /* kuna: unstructured goto to label_1005bd78c */ panic!("kuna: unstructured goto to label_1005bd78c");
          }
          v70 = a1[1];
          v66 = a1[2] as *mut u32;
          if (v66 != 0xffffffffffffffff as *mut u32 && (v50 = *(&mut v66[2] as *mut i64), *(&mut v66[2] as *mut i64) = v50 + 1, v50 < 0)) {
            (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
            return;
          }
          v127._0_16_ = *(&mut a1[3] as *mut [u8; 16]);
          v126 = ((v70 as u64) >> 0x20) as u32;
          v15 = v70 as u32;
          v19 = v66;
          __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v17,&mut v15);
          if v17 as u32 == 0 {
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10774caaa,0x34,0x1095169b0);
          }
          *(&mut v74[0x19] as *mut u64) = CONCAT44(v31,v17._4_4_);
          *(&mut v74[0x1b] as *mut u64) = CONCAT44(v114,v113);
          v11._4_4_ = v115;
          v11._0_4_ = v114;
          v11._8_8_ = v30 as u64;
          v16._0_4_ = v17 as u32;
          if v66 != 0xffffffffffffffff as *mut u32 {
            v70 = *(&mut v66[2] as *mut i64);
            *(&mut v66[2] as *mut i64) = v70 + -1;
            LORelease();
            if v70 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,0x50,8);
            }
          }
          __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v23,v16);
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v16);
          if v16._8_8_ != -1 {
            v70 = *((v16._8_8_ + 8) as *mut i64);
            *((v16._8_8_ + 8) as *mut i64) = v70 + -1;
            LORelease();
            if v70 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16._8_8_,0x50,8);
            }
          }
          v65 = **(&mut a0[0x82] as *mut *mut u64);
          **(&mut a0[0x82] as *mut *mut u64) = v65 + 1;
          if 0xffffffffffffffff <= v65 {
            (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
            return;
          }
          v70 = *(&mut a0[0x82] as *mut i64);
          v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v62 + 0x28,a0[0x40],a0[0x41]);
          v35 = SUB168(v13._0_16_,0);
          if (v35 != core::ptr::null_mut__ && ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v17), CONCAT44(v113,v31) == -0x5163a711ec642c27 && CONCAT44(v17._4_4_,v17 as u32) == -0x58713a7d42ee8aab)) {
            v64 = *v35 as *mut i64;
            v52 = v35[1] as *mut i64;
            v50 = *v64;
            *v64 = v50 + 1;
            if (v50 == -1 || (((v52 != core::ptr::null_mut__ && (v50 = *v52, *v52 = v50 + 1, 0 > v50)) || (v57 = *v71, *v71 = (v57 as i64 + 1) as *mut i64, v57 == 0xffffffffffffffff as *mut i64)))) {
              (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
              return;
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
            if v36 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1005be19c */ panic!("kuna: unstructured goto to label_1005be19c");
            }
            v78._8_8_ = 1;
            v78._0_8_ = 1;
            *v36 = v78._0_16_;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
            if v37 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1005be1fc */ panic!("kuna: unstructured goto to label_1005be1fc");
            }
            v79._8_8_ = 1;
            v79._0_8_ = 1;
            *v37 = v79._0_16_;
            v37[1] = v23._0_16_;
            v37[2] = v88._0_16_;
            v13._0_16_ = __RNvMs_NtNtCs8hsSsqM5tuH_9delta_app3app13thread_mountsNtB4_12ThreadMounts3new(v70,v64,v52,v71,v7,&mut a0[0x38],&mut v22,v36,0x109523400,v37,0x109523430,v62);
            v77 = SUB168(v13._0_16_,8);
            v65 = SUB168(v13._0_16_,0);
            loop {
              v96._0_16_ = v7._0_16_;
              v97._0_16_ = v10._0_16_;
              *((v62 + 0x568) as *mut i64) = *((v62 + 0x568) as *mut i64) + 1;
              v70 = *((v62 + 0x48) as *mut i64);
              if *((v70 + 0x10) as *mut i64) != 0 { // branch-flip
                __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(v70 + 0x10,v77,0xffffffff);
                v52 = *((v70 + 0x28) as *mut *mut i64);
                v57 = (*((v70 + 0x30) as *mut u32) as u64) as *mut i64;
                if v57 < v52 {
// label_1005bd858:
                  v35 = (*((v70 + 0x20) as *mut i64) + v57 as i64 * 0x10) as *mut u64;
                  v69 = *(&mut v35[1] as *mut u32);
                  v64 = ((v69 | 1) as u64) as *mut i64;
                  *((v70 + 0x30) as *mut u32) = *(v35 as *mut u32);
                  *v35 = 1;
                  *(&mut v35[1] as *mut u32) = v69 | 1;
                  v52 = v57;
                  /* kuna: unstructured goto to label_1005bd8e4 */ panic!("kuna: unstructured goto to label_1005bd8e4");
                }
              }
              else {
                *((v70 + 0x10) as *mut i64) = 8;
                v52 = *((v70 + 0x28) as *mut *mut i64);
                v57 = (*((v70 + 0x30) as *mut u32) as u64) as *mut i64;
                if v57 < v52 {
                  /* kuna: unstructured goto to label_1005bd858 */ panic!("kuna: unstructured goto to label_1005bd858");
                }
              }
              if v52 <= (0xfffffffe as *mut i64) {
                if v52 == *((v70 + 0x18) as *mut *mut i64) {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(v70 + 0x18);
                }
                v35 = (*((v70 + 0x20) as *mut i64) + v52 as i64 * 0x10) as *mut u64;
                v64 = 0x1 as *mut i64;
                *v35 = 1;
                *(&mut v35[1] as *mut u32) = 1;
                *((v70 + 0x28) as *mut i64) = v52 as i64 + 1;
                *((v70 + 0x30) as *mut i32) = v52 as i32 + 1;
// label_1005bd8e4:
                *((v70 + 0x34) as *mut i32) = *((v70 + 0x34) as *mut i32) + 1;
                v57 = (v70 + 0x10) as *mut i64;
                if *v57 == 8 {
                  *v57 = v76;
                  /* kuna: unstructured goto to label_1005bd904 */ panic!("kuna: unstructured goto to label_1005bd904");
                }
                loop {
                  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v57,0);
// label_1005bd904:
                  v13._0_16_ = dat_10774e840;
                  v70 = *((v62 + 0x48) as *mut i64);
// label_1005bd910:
                  v50 = *((v70 + 8) as *mut i64);
                  loop {
                    if v50 == -1 {
                      /* kuna: unstructured goto to label_1005bd90c */ panic!("kuna: unstructured goto to label_1005bd90c");
                    }
                    if v50 < 0 {
                      /* kuna: unstructured goto to label_1005be16c */ panic!("kuna: unstructured goto to label_1005be16c");
                    }
                    v1 = v50 + 1;
                    v56 = *((v70 + 8) as *mut i64);
                    v2 = v56 != v50;
                    v50 = v56;
                    if !(v2) {
                      break;
                    }
                  }
                  *((v70 + 8) as *mut i64) = v1;
                  v112 = SUB168(dat_10774e840,8);
                  v111 = SUB168(dat_10774e840,0);
                  v24 = v64 as u32;
                  v109 = v52 as u32;
                  v110 = v70;
                  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v18,&mut v24);
                  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v19,&mut v24);
                  v126 = ((v62 as u64) >> 0x20) as u32;
                  v15 = v62 as u32;
                  v53 = **(&mut a0[0x82] as *mut *mut u64);
                  **(&mut a0[0x82] as *mut *mut u64) = v53 + 1;
                  if 0xffffffffffffffff <= v53 {
                    (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
                    return;
                  }
                  v73 = *(&mut a0[0x82] as *mut u64);
                  v16._0_16_ = v96._0_16_;
                  v11._0_16_ = v97._0_16_;
                  v17._4_4_ = (((*(&mut a0[0x84] as *mut i64) + 0x10) as u64) >> 0x20) as u32;
                  v17._0_4_ = (*(&mut a0[0x84] as *mut i64) + 0x10) as u32;
                  v81._0_16_ = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsakq3HPjOKnm_10entity_ids14OrganizationIdEEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECs8hsSsqM5tuH_9delta_app(&mut v17);
                  v54 = SUB168(v81._0_16_,8);
                  v57 = SUB168(v81._0_16_,0);
                  v70 = v57[6];
                  v17._4_4_ = SUB164(v81._0_16_,4);
                  v17._0_4_ = SUB164(v81._0_16_,0);
                  v113 = 0;
                  v31 = 0;
                  if v54 != core::ptr::null_mut__ { // branch-flip
                    v55 = *v54 as *mut i64;
                    if v55 == &mut v57[2] {
                      *v54 = 3;
                    }
                    if v55 != &mut v57[2] {
                      /* kuna: unstructured goto to label_1005bd9dc */ panic!("kuna: unstructured goto to label_1005bd9dc");
                    }
                  }
                  else {
// label_1005bd9dc:
                    v50 = *v57;
                    *v57 = v50 + -1;
                    LORelease();
                    if v50 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsakq3HPjOKnm_10entity_ids14OrganizationIdEEE9drop_slowCs8hsSsqM5tuH_9delta_app(&mut v17,v54,v70);
                      v74 = &mut v15;
                    }
                  }
                  __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history27NewerSerializedVersionErrorEE9subscribeCs8hsSsqM5tuH_9delta_app(v26,&mut a0[0x84],v70);
                  __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app3app20standalone_worktreesNtB5_19StandaloneWorktrees3new(&mut v17,v73,v71,v16,v26,&mut v15);
                  if v127._0_8_ != -1 {
                    v70 = *((v127._0_8_ + 8) as *mut i64);
                    *((v127._0_8_ + 8) as *mut i64) = v70 + -1;
                    LORelease();
                    if v70 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127._0_8_,0x50,8);
                    }
                  }
                  if *((v62 + 0x148) as *mut i64) != 0 { // branch-flip
                    v77 = *((*((v62 + 0x140) as *mut i64) + *((v62 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
                  }
                  else {
                    v77 = 0;
                  }
                  v128 = v18._0_8_;
                  v129 = v18._8_8_;
                  v130._0_16_ = v131._0_16_;
                  *(&mut v74[2] as *mut [u8; 16]) = v13._0_16_;
                  v127._8_8_ = v77;
                  v15 = 5;
                  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v62,&mut v15);
                  v6._8_8_ = v111;
                  v6._0_8_ = v110;
                  v89 = v112;
                  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCs8hsSsqM5tuH_9delta_app(v62 + 0x58,v64,v52);
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1f0,0x10) as *mut *mut i64;
                  v72 = v71;
                  if v38 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_1005be1a8 */ panic!("kuna: unstructured goto to label_1005be1a8");
                  }
                  memcpy(v38,&mut v17,0x1f0);
                  v13._0_16_ = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCs8hsSsqM5tuH_9delta_app(v62 + 0x28,v64,v52,v38,0x10951adc8);
                  v47 = SUB168(v13._0_16_,8);
                  v53 = SUB168(v13._0_16_,0);
                  v72 = v38;
                  if v53 != 0 {
                    if *v47 as *mut *const () != core::ptr::null_mut__ {
                      (*(*v47 as *mut *const ()))();
                      v73 = v53;
                    }
                    v72 = v47;
                    if v47[1] != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v47[1],v47[2]);
                    }
                  }
                  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v62);
                  v16[0] = 1;
                  v15 = CONCAT31(v15._1_3_,0xff);
                  v17._4_4_ = ((v16 as u64) >> 0x20) as u32;
                  v17._0_4_ = v16 as u32;
                  v113 = ((&mut v20 as u64) >> 0x20) as u32;
                  v31 = SUB84(&mut v20,0);
                  v115 = ((&mut v15 as u64) >> 0x20) as u32;
                  v114 = SUB84(&mut v15,0);
                  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v62,&mut v20,_delta_app::idle_subagent_checkouts::IdleSubagentCheckouts_,0x39,&mut v17,0x10951dc20);
                  v69 = v15;
                  if v15 & 0xff == 0xff {
                    /* kuna: unstructured goto to label_1005be1c0 */ panic!("kuna: unstructured goto to label_1005be1c0");
                  }
                  v21._7_1_ = ((*((v74 as i64 + 1) as *mut u64) as u64) >> 0x38) as u8;
                  v21._0_7_ = *((v74 as i64 + 1) as *mut u64) as [u8; 7];
                  *((v75 as i64 + 7) as *mut *mut u32) = v19;
                  if *((a0 as i64 + 0x25a) as *mut u8) & 1 != 0 { // branch-flip
                    v53 = **(&mut a0[0x82] as *mut *mut u64);
                    **(&mut a0[0x82] as *mut *mut u64) = v53 + 1;
                    if 0xffffffffffffffff <= v53 {
                      (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
                      return;
                    }
                    v72 = *(&mut a0[0x82] as *mut *mut *mut i64);
                    v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v62 + 0x28,v20,v84);
                    v70 = SUB168(v13._0_16_,0);
                    if (v70 == 0 || ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v17), CONCAT44(v113,v31) != 0x3b8afd60f1f18a82 || CONCAT44(v17._4_4_,v17 as u32) != 0x6a5fcf73d5941081)) {
                      /* kuna: unstructured goto to label_1005be264 */ panic!("kuna: unstructured goto to label_1005be264");
                    }
                    v53 = **((v70 + 0x30) as *mut *mut u64);
                    **((v70 + 0x30) as *mut *mut u64) = v53 + 1;
                    if 0xffffffffffffffff <= v53 {
                      (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
                      return;
                    }
                    __RNvNtCs8hsSsqM5tuH_9delta_app24idle_subthread_checkouts8maintain(&mut v27,v72,*((v70 + 0x30) as *mut u64),&mut a0[0x38],v62);
                    if *((a0 as i64 + 0x259) as *mut u8) & 1 != 0 {
                      /* kuna: unstructured goto to label_1005bdc80 */ panic!("kuna: unstructured goto to label_1005bdc80");
                    }
// label_1005bdc44:
                    v73 = 0;
                    v63 = 1;
                  }
                  else {
                    v27 = 0x100;
                    if *((a0 as i64 + 0x259) as *mut u8) & 1 == 0 {
                      /* kuna: unstructured goto to label_1005bdc44 */ panic!("kuna: unstructured goto to label_1005bdc44");
                    }
// label_1005bdc80:
                    v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v62 + 0x28,v20,v84);
                    if (SUB168(v13._0_16_,0) == 0 || ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v17), CONCAT44(v113,v31) != 0x3b8afd60f1f18a82 || CONCAT44(v17._4_4_,v17 as u32) != 0x6a5fcf73d5941081)) {
                      /* kuna: unstructured goto to label_1005be264 */ panic!("kuna: unstructured goto to label_1005be264");
                    }
                    v70 = *((SUB168(v13._0_16_,0) + 0x30) as *mut i64);
                    v57 = *((v70 + 0x80) as *mut *mut i64);
                    if v57 != core::ptr::null_mut__ { // branch-flip
                      v50 = *v57;
                      *v57 = v50 + 1;
                      if v50 < 0 {
                        (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
                        return;
                      }
                      v57 = *((v70 + 0x80) as *mut *mut i64);
                      v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v62 + 0x28,a0[0x38],a0[0x39]);
                      v50 = SUB168(v13._0_16_,8);
                      v70 = SUB168(v13._0_16_,0);
                    }
                    else {
                      v57 = core::ptr::null_mut__;
                      v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v62 + 0x28,a0[0x38],a0[0x39]);
                      v50 = SUB168(v13._0_16_,8);
                      v70 = SUB168(v13._0_16_,0);
                    }
                    if v70 == 0 {
                      /* kuna: unstructured goto to label_1005be288 */ panic!("kuna: unstructured goto to label_1005be288");
                    }
                    (**((v50 + 0x18) as *mut *mut *const ()))(&mut v17);
                    if CONCAT44(v113,v31) != 0xc9d60661509f9b0 || CONCAT44(v17._4_4_,v17 as u32) != -0x7d03343d044ebdfb {
                      /* kuna: unstructured goto to label_1005be288 */ panic!("kuna: unstructured goto to label_1005be288");
                    }
                    v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v62 + 0x28,*((v70 + 0x570) as *mut u32),*((v70 + 0x574) as *mut u32));
                    v72 = SUB168(v13._0_16_,0);
                    if (v72 == core::ptr::null_mut__ || ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v17), CONCAT44(v113,v31) != -0x65e1c290a944f065 || CONCAT44(v17._4_4_,v17 as u32) != 0xb928a51cb515415)) {
                      /* kuna: unstructured goto to label_1005be2ac */ panic!("kuna: unstructured goto to label_1005be2ac");
                    }
                    v75 = &mut v15;
                    v70 = *v72[3];
                    *v72[3] = v70 + 1;
                    if v70 < 0 {
                      (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
                      return;
                    }
                    v74 = &mut v17 as *mut u32;
                    v118 = (v118 as u64 & 0xffffffffffffff00) as *mut i64;
                    v119 = 0xffffffffffffffff as *mut i64;
                    v121 = (v121 as u64 & 0xffffffffffffff00) as *mut i64;
                    v17._4_4_ = 0;
                    v17._0_4_ = 1;
                    v113 = ((v72[3] as u64) >> 0x20) as u32;
                    v31 = SUB84(v72[3],0);
                    v16[0] = 0xff;
                    v126 = ((v74 as u64) >> 0x20) as u32;
                    v15 = v74 as u32;
                    v127._0_8_ = v16 as u64;
                    v29 = v57;
                    v19 = &mut a0[0x38];
                    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v62,&mut a0[0x38],_delta_app::workspace::Workspace_,0x1f,&mut v15,0x10951e8a0);
                    v73 = v16[0] as u64;
                    if v16[0] == 0xff {
                      /* kuna: unstructured goto to label_1005be1c0 */ panic!("kuna: unstructured goto to label_1005be1c0");
                    }
                    v63 = v16[1];
                    v92 = SUB166(v16._0_16_,2);
                    v94 = SUB166(v16._0_16_,10);
                    v93 = SUB162(v16._0_16_,8);
                    if CONCAT44(v17._4_4_,v17 as u32) != 0 {
                      if v121 as u8 != b'\0' { // branch-flip
                        if v121 as u8 == 0x3 {
                          v72 = &mut v28;
                          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskTNtNtCshxvaOLs88l5_5alloc6string6StringINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB2A_6option6OptionNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringEINtNtB1X_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEENtNtNtB2A_3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v72);
                          v57 = v28;
                          /* kuna: unstructured goto to label_1005bde68 */ panic!("kuna: unstructured goto to label_1005bde68");
                        }
                      }
                      else {
                        v72 = &mut v29;
                        __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskTNtNtCshxvaOLs88l5_5alloc6string6StringINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB2A_6option6OptionNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringEINtNtB1X_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEENtNtNtB2A_3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v29);
                        v57 = v29;
// label_1005bde68:
                        if v57 != core::ptr::null_mut__ {
                          v70 = *v57;
                          *v57 = v70 + -1;
                          LORelease();
                          if v70 == 1 {
                            DataMemoryBarrier(2,1);
                            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuIBx_NtCs6SvTSpOxgPN_6anyhow5ErrorEEEEE9drop_slowCs3D23YHuNlAj_7deltadb(v72);
                          }
                        }
                      }
                      if v118 as u8 != b'\0' {
                        if v118 as u8 != 0x3 {
                          /* kuna: unstructured goto to label_1005bdef4 */ panic!("kuna: unstructured goto to label_1005bdef4");
                        }
                        if v117 as u8 == 0x3 {
                          v72 = &mut v17 as *mut *mut i64;
                          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskTNtNtCshxvaOLs88l5_5alloc6string6StringINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB2A_6option6OptionNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringEINtNtB1X_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEENtNtNtB2A_3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v30);
                          if v30 != core::ptr::null_mut__ {
                            v70 = *v30;
                            *v30 = v70 + -1;
                            LORelease();
                            if v70 == 1 {
                              DataMemoryBarrier(2,1);
                              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuIBx_NtCs6SvTSpOxgPN_6anyhow5ErrorEEEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v30);
                            }
                          }
                        }
                      }
                      v70 = *(CONCAT44(v113,v31) as *mut i64);
                      *(CONCAT44(v113,v31) as *mut i64) = v70 + -1;
                      LORelease();
                      if v70 == 1 {
                        DataMemoryBarrier(2,1);
                        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb16repository_store15RepositoryStoreE9drop_slowBK_(&mut v31);
                      }
                    }
                  }
// label_1005bdef4:
                  v50 = *((*(&mut a0[0x82] as *mut i64) + 0x10) as *mut i64);
                  v57 = *((v50 + 0x2f0) as *mut *mut i64);
                  v70 = *v57;
                  *v57 = v70 + 1;
                  if v70 < 0 {
                    (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
                    return;
                  }
                  v13._0_16_ = *((v50 + 0x2f0) as *mut [u8; 16]);
                  v53 = **(&mut a0[0x82] as *mut *mut u64);
                  **(&mut a0[0x82] as *mut *mut u64) = v53 + 1;
                  if 0xffffffffffffffff <= v53 {
                    (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
                    return;
                  }
                  v74 = *(&mut a0[0x82] as *mut *mut u32);
                  v57 = a1[1] as *mut i64;
                  v75 = a1[2] as *mut u32;
                  if (v75 != 0xffffffffffffffff as *mut u32 && (v70 = *(&mut v75[2] as *mut i64), *(&mut v75[2] as *mut i64) = v70 + 1, v70 < 0)) {
                    (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
                    return;
                  }
                  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v32,v62,s_109523478);
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v71 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x180,8) as *mut *mut i64;
                  if v71 != core::ptr::null_mut__ {
                    v82 = SUB168(v13._0_16_,0);
                    v83 = SUB168(v13._0_16_,8);
                    *v71 = v82;
                    v71[1] = v83;
                    v71[2] = v74 as *mut i64;
                    v71[3] = v57;
                    v71[4] = v75 as *mut i64;
                    v57 = a1[4] as *mut i64;
                    v71[5] = a1[3] as *mut i64;
                    v71[6] = v57;
                    a1 = &mut v21;
                    v71[0xd] = v102;
                    v71[0xe] = v103;
                    v71[0xf] = v104;
                    v71[0x10] = v105;
                    v71[0x11] = v106;
                    v71[0x12] = v107;
                    v71[0x13] = v108;
                    v71[7] = v32;
                    v71[8] = v98;
                    v71[9] = v99;
                    v71[10] = v100;
                    *(&mut v71[0xb] as *mut [u8; 16]) = v101._0_16_;
                    *(&mut v71[0x2f] as *mut u8) = 0;
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
                    if v35 != core::ptr::null_mut__ {
                      *v35 = v71 as u64;
                      v35[1] = 0x10951b668;
                      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(&mut v33,v62 + 0x298,v35,0x109519cd8,s_109523478);
                      v113 = ((v85 as u64) >> 0x20) as u32;
                      v31 = v85 as u32;
                      v17._4_4_ = v84;
                      v17._0_4_ = v20;
                      v30 = SUB168(v86._0_16_,8);
                      v115 = SUB164(v86._0_16_,4);
                      v114 = SUB164(v86._0_16_,0);
                      if a0[0x58] != 0 {
                        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a0[0x58]);
                        v70 = *(&mut a0[0x5a] as *mut i64);
                        if v70 != -1 {
                          v50 = *((v70 + 8) as *mut i64);
                          *((v70 + 8) as *mut i64) = v50 + -1;
                          LORelease();
                          if v50 == 1 {
                            DataMemoryBarrier(2,1);
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,0x50,8);
                          }
                        }
                      }
                      v8._4_4_ = v17._4_4_;
                      v8._0_4_ = v17 as u32;
                      v8._8_4_ = v31;
                      v8._12_4_ = v113;
                      v12._4_4_ = v115;
                      v12._0_4_ = v114;
                      v12._8_8_ = v30 as u64;
                      *(&mut a0[0x58] as *mut [u8; 16]) = v8._0_16_;
                      *(&mut a0[0x5c] as *mut [u8; 16]) = v12._0_16_;
                      if a0[0x60] != 0 {
                        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a0[0x60]);
                        v70 = *(&mut a0[0x62] as *mut i64);
                        if v70 != -1 {
                          v50 = *((v70 + 8) as *mut i64);
                          *((v70 + 8) as *mut i64) = v50 + -1;
                          LORelease();
                          if v50 == 1 {
                            DataMemoryBarrier(2,1);
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,0x50,8);
                          }
                        }
                      }
                      a0[0x60] = v64 as u32;
                      a0[0x61] = v52 as u32;
                      *(&mut a0[0x66] as *mut i64) = v89;
                      *(&mut a0[0x62] as *mut [u8; 16]) = v6._0_16_;
                      v64 = *(&mut a0[0x92] as *mut *mut i64);
                      if (v64 != core::ptr::null_mut__ && (v70 = *v64, *v64 = v70 + -1, v70 + -1 == 0)) {
                        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtNtCs8hsSsqM5tuH_9delta_app3app13thread_mounts6SharedE9drop_slowBJ_(&mut a0[0x92]);
                      }
                      *(&mut a0[0x92] as *mut u64) = v65;
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(&mut a0[0x1c]);
                      *(&mut a0[0x1c] as *mut u8) = v69 as u8;
                      *((a0 as i64 + 0x71) as *mut u64) = CONCAT17(v21._7_1_,v21 as [u8; 7]);
                      *(&mut a0[0x1e] as *mut i64) = CONCAT71(v90,v21._7_1_);
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(&mut a0[0x20]);
                      v5._2_14_ = v91._0_14_;
                      v5._0_2_ = v27;
                      *(&mut a0[0x20] as *mut [u8; 16]) = v5._0_16_;
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(&mut a0[0x24]);
                      *(&mut a0[0x24] as *mut u8) = v73 as u8;
                      *((a0 as i64 + 0x91) as *mut u8) = v63;
                      *((a0 as i64 + 0x92) as *mut u64) = CONCAT26(v93,v92);
                      *(&mut a0[0x26] as *mut i64) = CONCAT62(v94,v93);
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(&mut a0[0x28]);
                      *(&mut a0[0x28] as *mut i64) = v33;
                      *(&mut a0[0x2a] as *mut i64) = v95;
                      return;
                    }
// label_1005be19c:
                    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
                    v72 = v71;
// label_1005be1a8:
                    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x1f0);
                  }
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x180);
// label_1005be1c0:
                  v57 = __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10951d550) as *mut i64;
                  v71 = v72;
                  v65 = v73;
                }
              }
// label_1005be1e4:
              loop {
                __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(_SlotMap_is_full_,0xf,s_109554720);
// label_1005be1fc:
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
// label_1005be208:
                __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v17);
                v87 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x10776471d,0x1b,&mut v17);
                v22 = -1;
                v68 = v87;
// label_1005bd78c:
                v126 = ((v68 as u64) >> 0x20) as u32;
                v15 = v68 as u32;
                v17._4_4_ = ((&mut v15 as u64) >> 0x20) as u32;
                v17._0_4_ = &mut v15 as u32;
                v113 = 1;
                v31 = 0x6ce48ac;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v25,0x10776473d,&mut v17);
                __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v17,v25,s_109523460);
                __RNvNtCs5yj3heXl1W2_12delta_common12error_banner12report_error(&mut v17,v62);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs8hsSsqM5tuH_9delta_app(&mut v17);
                v77 = CONCAT44(v126,v15);
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
                if v36 != core::ptr::null_mut__ {
                  break;
                }
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
              }
              v80._8_8_ = 1;
              v80._0_8_ = 1;
              *v36 = v80._0_16_;
              *(v36[1] as *mut u64) = v77;
              __RINvMse_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStore24wait_for_external_claimsINtNtNtCsbUEgOCc5a7I_12futures_util6future5ready5ReadyINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEECs8hsSsqM5tuH_9delta_app(&mut v71[2],1,v36);
              v65 = 0;
              v77 = v46;
            }
          }
          /* kuna: unstructured goto to label_1005be2d0 */ panic!("kuna: unstructured goto to label_1005be2d0");
        }
        if NEON_umaxv(CONCAT17(-(SUB161(v81._0_16_,7) == 0xff),CONCAT16(-(SUB161(v81._0_16_,6) == 0xff),CONCAT15(-(SUB161(v81._0_16_,5) == 0xff),CONCAT14(-(SUB161(v81._0_16_,4) == 0xff),CONCAT13(-(SUB161(v81._0_16_,3) == 0xff),CONCAT12(-(SUB161(v81._0_16_,2) == 0xff),CONCAT11(-(SUB161(v81._0_16_,1) == 0xff),-(SUB161(v81._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v70 += 8;
        v53 = v53 + v70 & v51;
        v81._0_8_ = *((v50 + v53) as *mut u64);
        v81._8_8_ = 0;
        v65 = CONCAT17(-((v81._0_8_ >> 0x38) as u8 == SUB161(v13._0_16_,7)),CONCAT16(-((v81._0_8_ >> 0x30) as u8 == SUB161(v13._0_16_,6)),CONCAT15(-((v81._0_8_ >> 0x28) as u8 == SUB161(v13._0_16_,5)),CONCAT14(-((v81._0_8_ >> 0x20) as u8 == SUB161(v13._0_16_,4)),CONCAT13(-((v81._0_8_ >> 0x18) as u8 == SUB161(v13._0_16_,3)),CONCAT12(-((v81._0_8_ >> 0x10) as u8 == SUB161(v13._0_16_,2)),CONCAT11(-((v81._0_8_ >> 8) as u8 == SUB161(v13._0_16_,1)),-(v81._0_8_ as u8 == SUB161(v13._0_16_,0))))))))) & 0x8080808080808080;
      }
    }
    *((v62 + 0x568) as *mut i64) = *((v62 + 0x568) as *mut i64) + 1;
    v67 = *((v62 + 0x48) as *mut i64);
    if *((v67 + 0x10) as *mut i64) != 0 {
      /* kuna: unstructured goto to label_1005bd1a4 */ panic!("kuna: unstructured goto to label_1005bd1a4");
    }
    *((v67 + 0x10) as *mut i64) = 8;
    v65 = *((v67 + 0x28) as *mut u64);
    v53 = *((v67 + 0x30) as *mut u32) as u64;
    if v65 <= v53 {
      /* kuna: unstructured goto to label_1005bd1c0 */ panic!("kuna: unstructured goto to label_1005bd1c0");
    }
  }
  else {
// label_1005bd198:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
    v77 = v45;
// label_1005bd1a4:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(v67 + 0x10,v77,0xffffffff);
    v65 = *((v67 + 0x28) as *mut u64);
    v53 = *((v67 + 0x30) as *mut u32) as u64;
    if v65 <= v53 {
// label_1005bd1c0:
      if 0xfffffffe < v65 {
        /* kuna: unstructured goto to label_1005be1e4 */ panic!("kuna: unstructured goto to label_1005be1e4");
      }
      if v65 == *((v67 + 0x18) as *mut u64) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(v67 + 0x18);
      }
      v35 = (*((v67 + 0x20) as *mut i64) + v65 * 0x10) as *mut u64;
      v69 = 1;
      *v35 = 1;
      *(&mut v35[1] as *mut u32) = 1;
      *((v67 + 0x28) as *mut u64) = v65 + 1;
      *((v67 + 0x30) as *mut i32) = v65 as i32 + 1;
      /* kuna: unstructured goto to label_1005bd204 */ panic!("kuna: unstructured goto to label_1005bd204");
    }
  }
  v35 = (*((v67 + 0x20) as *mut i64) + v53 * 0x10) as *mut u64;
  v69 = *(&mut v35[1] as *mut u32) | 1;
  *((v67 + 0x30) as *mut u32) = *(v35 as *mut u32);
  *v35 = 1;
  *(&mut v35[1] as *mut u32) = v69;
  v65 = v53;
// label_1005bd204:
  *((v67 + 0x34) as *mut i32) = *((v67 + 0x34) as *mut i32) + 1;
  v64 = (v67 + 0x10) as *mut i64;
  if *v64 != 8 { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v64,0);
  }
  else {
    *v64 = v76;
  }
  v13._0_16_ = dat_107750008;
  v70 = *((v62 + 0x48) as *mut i64);
  loop {
    v50 = *((v70 + 8) as *mut i64);
    while v50 != -1 {
      if v50 < 0 {
        /* kuna: unstructured goto to label_1005be16c */ panic!("kuna: unstructured goto to label_1005be16c");
      }
      v1 = v50 + 1;
      v56 = *((v70 + 8) as *mut i64);
      v2 = v56 == v50;
      v50 = v56;
      if v2 {
        *((v70 + 8) as *mut i64) = v1;
        v18._4_4_ = v65 as i32;
        v18._0_4_ = v69;
        v18._8_8_ = v70;
        v131._0_16_ = dat_107750008;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v16,v18);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v19,v18);
        v126 = ((v62 as u64) >> 0x20) as u32;
        v15 = v62 as u32;
        __RNvMs_NtCs8IpwkmZUuEM_11thread_view20background_terminalsNtB4_19BackgroundTerminals3new(&mut v17);
        if v127._0_8_ != -1 {
          v70 = *((v127._0_8_ + 8) as *mut i64);
          *((v127._0_8_ + 8) as *mut i64) = v70 + -1;
          LORelease();
          if v70 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127._0_8_,0x50,8);
          }
        }
        if *((v62 + 0x148) as *mut i64) != 0 { // branch-flip
          v77 = *((*((v62 + 0x140) as *mut i64) + *((v62 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
        }
        else {
          v77 = 0;
        }
        v128 = v16._0_8_;
        v129 = v16._8_8_;
        v130._0_16_ = v11._0_16_;
        *(&mut v74[2] as *mut [u8; 16]) = v13._0_16_;
        v127._8_8_ = v77;
        v15 = 5;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v62,&mut v15);
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8IpwkmZUuEM_11thread_view20background_terminals19BackgroundTerminalsECs8hsSsqM5tuH_9delta_app(&mut v15,v62 + 0x28,v18,&mut v17);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v62);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtNtCs8IpwkmZUuEM_11thread_view20background_terminals25GlobalBackgroundTerminalsECs8hsSsqM5tuH_9delta_app(v62,&mut v15);
        /* kuna: unstructured goto to label_1005bd340 */ panic!("kuna: unstructured goto to label_1005bd340");
      }
    }
    InstructionSynchronizationBarrier();
  }
// label_1005bd90c:
  InstructionSynchronizationBarrier();
  /* kuna: unstructured goto to label_1005bd910 */ panic!("kuna: unstructured goto to label_1005bd910");
// label_1005be16c:
  v17._4_4_ = 1;
  v17._0_4_ = 0x9568670;
  v113 = 1;
  v31 = 0x12357b0;
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109365fd1,&mut v17,s_109568680);
  (*(SoftwareBreakpoint(1,0x1005be19c) as *mut *const ()))();
  return;
}