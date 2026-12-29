// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100446440
// Symbol: __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView10split_pane
// Demangled: <delta_app::native_thread_view::NativeThreadView>::split_pane

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView10split_pane(mut a0: i64, mut a1: u8, mut a2: *mut *const (), mut a3: *mut i64, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: u64)
{
  let mut v1: u8; // w8 | w9
  let mut v2: u8; // stack - 0x4e8 | stack - 0x758 | w24 | w8 | w9
  let mut v3: [u8; 16]; // d0 | q0 | q1 | stack - 0x220 | stack - 0x588 | stack - 0x590 | stack - 0x5b0 | stack - 0x750 | w8
  let mut v4: [u8; 16]; // q0 | stack - 0x200
  let mut v5: i64; // x16
  let mut v6: [u8; 7]; // tmp
  let mut v7: [u8; 7]; // tmp
  let mut v8: *mut u64; // x19
  let mut v9: [u8; 16]; // q0 | stack - 0x294 | stack - 0x298 | stack - 0x29c | stack - 0x2a0 | stack - 0x528
  let mut v10: [u8; 16]; // stack - 0x218 | x1:x0
  let mut v11: [u8; 16]; // stack - 0x5af
  let mut v12: u32; // stack - 0x4e4 | stack - 0x584
  let mut v13: i32; // stack - 0x2a0 | stack - 0x4f0 | stack - 0x590 | w8
  let mut v14: i32; // stack - 0x4f0 | w1 | w8
  let mut v15: *mut *const (); // d0 | stack - 0x590 | stack - 0x758 | w8
  let mut v16: [u8; 16]; // d0 | q0 | stack - 0x218 | stack - 0x220 | stack - 0x588 | stack - 0x750 | x0 | x8
  let mut v17: u32; // stack - 0x4e8 | stack - 0x588 | stack - 0x758 | w24 | w8
  let mut v18: *mut *const (); // q0 | stack - 0x6a0
  let mut v19: *mut *const (); // d0 | d1 | q1 | q2 | stack - 0x520 | stack - 0x578 | stack - 0x6e8
  let mut v20: i64; // d0 | q0 | stack - 0x220 | stack - 0x278 | stack - 0x4e8 | stack - 0x588 | stack - 0x750 | x21
  let mut v21: *mut *const (); // d0 | d1 | q0 | q2 | stack - 0x2c0 | stack - 0x330 | stack - 0x570 | stack - 0x588 | stack - 0x6d8 | stack - 0x708 | stack - 0x738 | stack - 0x768 | x2 | x28 | x8
  let mut v22: [u8; 16]; // q0 | stack - 0x278 | stack - 0x280 | stack - 0x350 | stack - 0x388 | stack - 0x4e8 | stack - 0x588 | stack - 0x750 | w1 | w2 | x0 | x21
  let mut v23: *mut i64; // d0 | stack - 0x4d0 | stack - 0x558 | x8
  let mut v24: *mut i64; // d0 | q0 | ram 0x106fe70b0 | stack - 0x4c8 | x8
  let mut v25: *mut i64; // q0 | ram 0x106fe70b8 | stack - 0x1f0 | stack - 0x4c0 | x8
  let mut v26: u8; // stack - 0x759 | w1
  let mut v27: *mut *const (); // d0 | d1 | q2 | stack - 0x520 | stack - 0x5c0 | stack - 0x6e8
  let mut v28: [u8; 16]; // d0 | q0 | stack - 0x2b8 | stack - 0x2c0 | stack - 0x600 | x0
  let mut v29: i32; // stack - 0x2a0 | stack - 0x4f0 | w1
  let mut v30: u64; // stack - 0x218 | stack - 0x5e8 | x8
  let mut v31: [u8; 8]; // stack - 0x470
  let mut v32: *mut i64; // stack - 0x4b8 | x8
  let mut v33: *mut *mut *const (); // stack - 0x498 | x10 | x8
  let mut v34: [*mut i64; 2]; // stack - 0x480 | x8
  let mut v35: *mut i64; // q3 | stack - 0x4b8 | stack - 0x608
  let mut v36: [u8; 17]; // stack - 0x71
  let mut v37: [u8; 16]; // q0 | stack - 0x220 | stack - 0x280 | stack - 0x5e0 | x8
  let mut v38: u8; // stack - 0x72 | w8
  let mut v39: *mut *const (); // stack - 0x258 | stack - 0x640 | x9
  let mut v40: [u8; 8]; // stack - 0x460
  let mut v41: [*mut i64; 2]; // stack - 0x458 | x8
  let mut v42: *mut i64; // d0 | ram 0x107397cf0 | ram 0x107397cf8 | stack - 0x4a8 | x8
  let mut v43: *mut *const (); // d1 | q0 | q1 | stack - 0x198 | stack - 0x2b8 | stack - 0x6c8
  let mut v44: *mut i64; // d2 | q1 | stack - 0x190 | stack - 0x2b0 | stack - 0x6c0 | x8
  let mut v45: *mut i64; // d2 | q0 | q1 | stack - 0x1e0 | stack - 0x290 | stack - 0x710 | x8
  let mut v46: bool; // tmpzr | zr
  let mut v47: i64; // tmp_ldxn | x0 | x25 | x26 | x8 | x9
  let mut v48: i64; // stack - 0x278 | stack - 0x4e8 | stack - 0x588 | stack - 0x750 | tmp_ldxn | x0 | x21 | x8
  let mut v49: *mut *const (); // stack - 0x328 | tmp_ldxn | x0 | x8
  let mut v50: u64; // x0
  let mut v51: *mut [u8; 16]; // stack - 0x280 | stack - 0x770 | x19 | x8
  let mut v52: i64; // x8
  let mut v53: i64; // x9
  let mut v54: i64; // x20 | x25
  let mut v55: u32; // stack - 0x4e8 | stack - 0x588 | w24
  let mut v56: *mut [u8; 16]; // stack - 0x770 | x10 | x8
  let mut v57: *mut i32; // d1 | q0 | stack - 0x218 | stack - 0x580 | stack - 0x748 | x25
  let mut v58: u64; // q1 | stack - 0x578 | stack - 0x740 | x8
  let mut v59: *mut *const (); // d0 | stack - 0x2c0 | stack - 0x570 | stack - 0x738
  let mut v60: *mut *const (); // q0 | stack - 0x2b8 | stack - 0x568 | stack - 0x730
  let mut v61: *mut *const (); // d1 | stack - 0x2b0 | stack - 0x728 | x8
  let mut v62: *mut i64; // d1 | q1 | stack - 0x720
  let mut v63: *mut i64; // d0 | d1 | q1 | stack - 0x718
  let mut v64: *mut i64; // d2 | q0 | q1 | stack - 0x290 | stack - 0x710 | x8
  let mut v65: *mut *const (); // d0 | d1 | q2 | stack - 0x708
  let mut v66: *mut *const (); // d0 | q0 | q1 | stack - 0x590 | stack - 0x700 | x12
  let mut v67: *mut *const (); // d0 | d1 | q0 | stack - 0x588 | stack - 0x6f8
  let mut v68: *mut i64; // d1 | d2 | q0 | q1 | stack - 0x528 | stack - 0x580 | stack - 0x6f0
  let mut v69: *mut *const (); // d0 | q0 | q1 | stack - 0x570 | stack - 0x6e0 | x11
  let mut v70: *mut *const (); // d0 | q0 | stack - 0x568 | stack - 0x6d8 | x10 | x8
  let mut v71: *mut *const (); // d0 | d1 | q0 | stack - 0x2c0 | stack - 0x560 | stack - 0x6d0 | x14 | x8
  let mut v72: *mut *const (); // d1 | q0 | q1 | stack - 0x2b8 | stack - 0x6c8
  let mut v73: *mut i64; // d2 | q1 | stack - 0x2b0 | stack - 0x6c0 | x8
  let mut v74: *mut i64; // d0 | d1 | q2 | stack - 0x2a0 | stack - 0x6b8
  let mut v75: *mut i64; // q0 | q1 | stack - 0x298 | stack - 0x6b0 | x8
  let mut v76: *mut *const (); // d0 | stack - 0x290 | stack - 0x6a8 | x8
  let mut v77: *mut *const (); // d0 | stack - 0x698
  let mut v78: u32; // stack - 0x690 | w26
  let mut v79: u32; // stack - 0x68c
  let mut v80: *mut *const (); // d1 | stack - 0x688
  let mut v81: *mut *const (); // q1 | stack - 0x680
  let mut v82: *mut *const (); // stack - 0x678 | x8
  let mut v83: u64; // stack - 0x2b0 | stack - 0x660 | x8
  let mut v84: [u8; 16]; // q0 | stack - 0x2a0 | stack - 0x658
  let mut v85: u64; // stack - 0x290 | stack - 0x648 | x8
  let mut v86: *mut *const (); // d0 | stack - 0x640 | x9
  let mut v87: u8; // stack - 0x638 | w8
  let mut v88: [u8; 7]; // stack - 0x637
  let mut v89: u8; // stack - 0x630
  let mut v90: [u8; 7]; // stack - 0x62f
  let mut v91: u8; // stack - 0x628
  let mut v92: [u8; 7]; // stack - 0x627
  let mut v93: u8; // stack - 0x620
  let mut v94: [u8; 7]; // stack - 0x61f
  let mut v95: u8; // stack - 0x618
  let mut v96: [u8; 7]; // stack - 0x617
  let mut v97: *mut i64; // d3 | q0 | stack - 0x1f0 | stack - 0x4c0 | stack - 0x610 | x8
  let mut v98: i64; // d2 | stack - 0x4b0 | stack - 0x600 | x0
  let mut v99: *mut i64; // q2 | stack - 0x4a8 | stack - 0x5f8
  let mut v100: u64; // stack - 0x4a0 | stack - 0x5f0 | x8
  let mut v101: [u8; 16]; // q1 | stack - 0x210 | stack - 0x270 | stack - 0x5d0
  let mut v102: *mut *const (); // d0 | q0 | q1 | stack - 0x5b8 | stack - 0x6e0
  let mut v103: u64; // q1 | stack - 0x578 | stack - 0x580 | stack - 0x5a0 | stack - 0x740 | x8
  let mut v104: u32; // stack - 0x29c | stack - 0x4ec | stack - 0x58c
  let mut v105: u32; // stack - 0x298 | stack - 0x4e8 | stack - 0x588 | w13
  let mut v106: u32; // stack - 0x294 | stack - 0x4e4 | stack - 0x584
  let mut v107: u32; // stack - 0x290 | stack - 0x4e0 | stack - 0x580
  let mut v108: u32; // stack - 0x28c | stack - 0x4dc | stack - 0x57c
  let mut v109: u8; // stack - 0x578
  let mut v110: i32; // stack - 0x577 | w2
  let mut v111: [u8; 3]; // stack - 0x573
  let mut v112: [u8; 16]; // q0 | stack - 0x4dc | stack - 0x4e0 | stack - 0x4e4 | stack - 0x4e8 | stack - 0x570
  let mut v113: [u8; 16]; // q1 | stack - 0x4d8 | stack - 0x560
  let mut v114: *mut i64; // d0 | d1 | q0 | q1 | stack - 0x4c8 | stack - 0x550 | stack - 0x718
  let mut v115: *mut i64; // d2 | q0 | q1 | stack - 0x290 | stack - 0x4c0 | stack - 0x548 | stack - 0x710 | x8
  let mut v116: *mut *const (); // d0 | d1 | q2 | stack - 0x540 | stack - 0x708
  let mut v117: *mut *const (); // q0 | q1 | stack - 0x538 | stack - 0x700
  let mut v118: *mut *const (); // d0 | d1 | stack - 0x530 | stack - 0x6f8
  let mut v119: *mut *const (); // d0 | q0 | q1 | stack - 0x518 | stack - 0x6e0 | x8
  let mut v120: *mut *const (); // d0 | stack - 0x510 | stack - 0x5c0
  let mut v121: *mut *const (); // q0 | stack - 0x508 | stack - 0x5b8
  let mut v122: u8; // stack - 0x500 | stack - 0x690 | w26
  let mut v123: u32; // stack - 0x29c | stack - 0x4ec
  let mut v124: u32; // stack - 0x4e4 | stack - 0x584
  let mut v125: u32; // stack - 0x4e0
  let mut v126: u32; // stack - 0x4dc
  let mut v127: i64; // q0 | q1 | ram 0x107397598 | stack - 0x4d8 | stack - 0x560 | x1
  let mut v128: i64; // stack - 0x4b0 | w8
  let mut v129: u64; // stack - 0x4a0 | w8
  let mut v130: *mut *const (); // stack - 0x490 | x8
  let mut v131: u64; // stack - 0x488 | w8
  let mut v132: i64; // stack - 0x468 | x0
  let mut v133: u8; // stack - 0x448 | w8
  let mut v134: *mut u64; // stack - 0x438 | x8
  let mut v135: [u8; 16]; // q0 | stack - 0x388
  let mut v136: [u8; 16]; // q1 | stack - 0x378
  let mut v137: [u8; 16]; // q0 | stack - 0x350
  let mut v138: [u8; 16]; // q1 | stack - 0x340
  let mut v139: *mut *const (); // d0 | d1 | q0 | q1 | stack - 0x2b8 | stack - 0x2c0 | stack - 0x328 | stack - 0x568 | stack - 0x6d0 | stack - 0x700 | stack - 0x730 | x0
  let mut v140: *mut *const (); // d0 | d1 | q0 | q1 | stack - 0x2b0 | stack - 0x2b8 | stack - 0x320 | stack - 0x6c8 | stack - 0x6f8 | stack - 0x728 | x8
  let mut v141: *mut i64; // d1 | d2 | q0 | q1 | stack - 0x2b0 | stack - 0x318 | stack - 0x528 | stack - 0x6c0 | stack - 0x6f0 | stack - 0x720 | x8
  let mut v142: *mut i64; // d0 | d1 | q1 | q2 | stack - 0x2a0 | stack - 0x310 | stack - 0x6b8 | stack - 0x718
  let mut v143: *mut i64; // d2 | q0 | q1 | stack - 0x290 | stack - 0x298 | stack - 0x308 | stack - 0x6b0 | stack - 0x710 | x8
  let mut v144: *mut *const (); // d0 | d1 | q2 | stack - 0x290 | stack - 0x300 | stack - 0x6a8 | stack - 0x708 | x8
  let mut v145: *mut *const (); // q0 | q1 | stack - 0x2f8 | stack - 0x6a0 | stack - 0x700
  let mut v146: *mut *const (); // d0 | d1 | stack - 0x2f0 | stack - 0x698 | stack - 0x6f8
  let mut v147: *mut i64; // d2 | q0 | q1 | stack - 0x2e8 | stack - 0x528 | stack - 0x6f0
  let mut v148: *mut *const (); // d0 | d1 | q2 | stack - 0x2e0 | stack - 0x520 | stack - 0x688 | stack - 0x6e8
  let mut v149: *mut *const (); // d0 | q0 | q1 | stack - 0x2d8 | stack - 0x680 | stack - 0x6e0
  let mut v150: *mut *const (); // d0 | q0 | stack - 0x2d0 | stack - 0x678 | stack - 0x6d8 | x8
  let mut v151: [u8; 16]; // q1 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x5f0 | stack - 0x660 | x8
  let mut v152: u32; // stack - 0x29c | stack - 0x4ec
  let mut v153: u32; // stack - 0x298 | stack - 0x4e8
  let mut v154: u32; // stack - 0x294 | stack - 0x4e4
  let mut v155: u32; // stack - 0x290 | stack - 0x4e0
  let mut v156: u32; // stack - 0x28c | stack - 0x4dc
  let mut v157: i64; // stack - 0x288 | stack - 0x4d8
  let mut v158: [u8; 16]; // q1 | stack - 0x270 | stack - 0x340 | stack - 0x378
  let mut v159: u8; // stack - 0x250 | stack - 0x638 | w8
  let mut v160: u64; // d0 | stack - 0x24f
  let mut v161: u64; // q0 | stack - 0x247
  let mut v162: u64; // d0 | stack - 0x23f
  let mut v163: [u8; 7]; // stack - 0x237 | stack - 0x61f
  let mut v164: u8; // stack - 0x230 | stack - 0x618
  let mut v165: [u8; 7]; // stack - 0x22f | stack - 0x617
  let mut v166: *mut i64; // q0 | stack - 0x228 | stack - 0x610
  let mut v167: [u8; 16]; // q1 | q2 | stack - 0x210 | stack - 0x578 | stack - 0x5c8 | stack - 0x740 | w8 | x8
  let mut v168: *mut i64; // d1 | q1 | stack - 0x1f0 | stack - 0x4c0 | stack - 0x720 | x8
  let mut v169: *mut i64; // d0 | d1 | q1 | stack - 0x1e8 | stack - 0x718 | w8
  let mut v170: *mut *const (); // d0 | d1 | q2 | stack - 0x1d8 | stack - 0x708
  let mut v171: *mut i64; // d2 | q0 | q1 | stack - 0x1c0 | stack - 0x528 | stack - 0x6f0
  let mut v172: *mut *const (); // d0 | d1 | q2 | stack - 0x1b8 | stack - 0x520 | stack - 0x6e8
  let mut v173: *mut *const (); // d0 | q0 | q1 | stack - 0x1b0 | stack - 0x6e0
  let mut v174: *mut *const (); // d0 | q0 | stack - 0x1a8 | stack - 0x6d8 | x8
  let mut v175: *mut *const (); // d0 | d1 | q0 | stack - 0x1a0 | stack - 0x2c0 | stack - 0x6d0
  let mut v176: *mut i64; // d0 | d1 | q2 | stack - 0x188 | stack - 0x2a0 | stack - 0x6b8
  let mut v177: *mut i64; // q0 | q1 | stack - 0x180 | stack - 0x298 | stack - 0x6b0 | x8
  let mut v178: *mut u64; // stack - 0xb8 | x8
  let mut v179: *mut u64; // stack - 0x80 | x8
  
  v54 = *a3;
  v13 = CONCAT31(v13._1_3_,1);
  v48 = a0 + 0x31a0;
  v17 = CONCAT31(v17._1_3_,0xfe);
  v57 = &mut v14;
  v26 = a1;
  v15 = &mut v13 as *mut *const ();
  v20 = v48;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v54,v48,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v15,0x10950af28,a6,a7,0);
  v2 = v17 as u8;
  v55 = v17 & 0xff;
  if v55 == 0xfe {
    /* kuna: unstructured goto to label_1004474bc */ panic!("kuna: unstructured goto to label_1004474bc");
  }
  v47 = CONCAT44(v123,v14);
  memcpy(v16,(&mut v17 as i64 + 1) as *mut (),0x117);
  if v55 == 0xff {
    return;
  }
  v56 = &mut v18 as *mut [u8; 16];
  v15 = CONCAT71(v15._1_7_,v2) as *mut *const ();
  memcpy((&mut v15 as u64 | 1) as *mut (),v16,0x117);
  v1 = v2 - 3;
  if v2 <= 2 {
    v1 = 2;
  }
  if 2 <= v1 { // branch-flip
    if v1 == 2 {
      v87 = 0x2;
      /* kuna: unstructured goto to label_1004466bc */ panic!("kuna: unstructured goto to label_1004466bc");
    }
    v104 = ((v66 as u64) >> 0x20) as u32;
    v13 = v66 as i32;
    v106 = ((v67 as u64) >> 0x20) as u32;
    v105 = v67 as u32;
    v108 = ((v68 as u64) >> 0x20) as u32;
    v107 = SUB84(v68,0);
    v111 = ((v19 as u64) >> 0x28) as [u8; 3];
    v110 = ((v19 as u64) >> 8) as i32;
    v109 = SUB81(v19,0);
    v112._8_8_ = v70 as u64;
    v112._0_8_ = v69 as u64;
    v113._0_8_ = v71 as u64;
    if *((a0 + 0x2f50) as *mut i64) != 0 {
      v53 = *((a0 + 0x2f48) as *mut i64);
      v52 = *((a0 + 0x2f50) as *mut i64) * 0x78;
      v105._0_1_ = v67 as u8;
      v107._0_1_ = SUB81(v68,0); // branch-flip
      v6 = ((v67 as u64) >> 8) as [u8; 7];
      v7 = ((v68 as u64) >> 8) as [u8; 7];
      if v67 as u64 & 1 != 0 {
        v5 = CONCAT17(v107 as u8,v6);
        loop {
          if ((*((v53 + 0x70) as *mut i64) == v47 && (*((v53 + 0x40) as *mut *mut *const ()) == v70 && *((v53 + 0x38) as *mut *mut *const ()) == v69)) && ((*((v53 + 0x18) as *mut *mut *const ()) == v66 && (((v46 = *((v53 + 0x20) as *mut u8) == v105 as u8, v46 && (*((v53 + 0x29) as *mut i64) == CONCAT17(v109,v7) && *((v53 + 0x21) as *mut i64) == v5)) && (*((v53 + 0x48) as *mut *mut *const ()) == v71)))))) {
            /* kuna: unstructured goto to label_100446b44 */ panic!("kuna: unstructured goto to label_100446b44");
          }
          v53 += 0x78;
          v52 -= 0x78;
          if !(v52 != 0) {
            break;
          }
        }
      }
      else {
        loop {
          if ((((*((v53 + 0x70) as *mut i64) == v47 && (*((v53 + 0x40) as *mut *mut *const ()) == v70 && *((v53 + 0x38) as *mut *mut *const ()) == v69)) && (*((v53 + 0x18) as *mut *mut *const ()) == v66)) && ((v46 = *((v53 + 0x20) as *mut u8) == v105 as u8, v46 && (v5 = CONCAT17(v107 as u8,v6), (*((v53 + 0x21) as *mut i64) == v5 && *((v53 + 0x29) as *mut i64) == CONCAT17(v109,v7)) && *((v53 + 0x31) as *mut i32) == v110)))) && (*((v53 + 0x48) as *mut *mut *const ()) == v71)) {
            /* kuna: unstructured goto to label_100446b44 */ panic!("kuna: unstructured goto to label_100446b44");
          }
          v53 += 0x78;
          v52 -= 0x78;
          if !(v52 != 0) {
            break;
          }
        }
      }
    }
    if dat_109a3e0f8 <= 1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs6GMvA002GQE_4pane14PaneItemSourceECs8hsSsqM5tuH_9delta_app(&mut v15); // return-dupe
      return;
    }
    v139 = __RNvXsH_NtCsd3o7nXBhynO_6thread9subagentsNtB5_19AttachedSubagentRefNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    v10._8_8_ = 0;
    v10._0_8_ = v16._8_8_;
    v16._0_16_ = v10._0_16_ << 0x40;
    v33 = &mut v21;
    v129 = 0x109350856;
    v126 = ((dat_107397590 as u64) >> 0x20) as u32;
    v125 = dat_107397590 as u32;
    v42 = dat_107397cf0;
    v130 = v16 as *mut *const ();
    v21 = &mut v13 as *mut *const ();
  }
  else {
    v51 = &mut v19 as *mut [u8; 16];
    if v1 != 0 {
      v51 = v56;
    }
    v22._0_8_ = v51 as u64;
    v21 = &mut v20 as *mut *const ();
    v16._0_16_ = *v51;
    __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread8worktree(&mut v14,a0,v16);
    if v17 as u8 != 0x2 {
      v47 = *(v23 as *mut i64);
      *(v23 as *mut i64) = v47 + -1;
      LORelease();
      if v47 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v23);
      }
      v47 = *v24;
      *v24 = v47 + -1;
      if v47 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCs3D23YHuNlAj_7deltadb6client8TimelineEE9drop_slowB1i_(&mut v24);
      }
      v47 = *v25;
      *v25 = v47 + -1;
      LORelease();
      if v47 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb9replicate12TypeRegistryE9drop_slowBK_(&mut v25);
      }
      v87 = 0x2;
// label_1004466bc:
      v104 = ((&mut v26 as u64) >> 0x20) as u32;
      v13 = &mut v26 as i32;
      v106 = ((a2 as u64) >> 0x20) as u32;
      v105 = a2 as u32;
      v16._0_8_ = 2;
      v123 = ((&mut v13 as u64) >> 0x20) as u32;
      v14 = &mut v13 as i32;
      v124 = ((v48 as u64) >> 0x20) as u32;
      v12 = v124;
      v17 = v48 as u32;
      v55 = v17;
      v126 = ((v16 as u64) >> 0x20) as u32;
      v125 = SUB84(v16,0);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v54,v48,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v14,0x10950aed8);
      if v16._0_8_ as *mut *const () == 0x2 as *mut *const () {
        /* kuna: unstructured goto to label_1004474bc */ panic!("kuna: unstructured goto to label_1004474bc");
      }
      if v16._0_8_ & 1 == 0 {
        if (v87 != 0x2 && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v35), v98 != -1)) {
          v48 = *((v98 + 8) as *mut i64);
          *((v98 + 8) as *mut i64) = v48 + -1;
          LORelease();
          if v48 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,0x50,8);
          }
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs6GMvA002GQE_4pane14PaneItemSourceECs8hsSsqM5tuH_9delta_app(&mut v15);
        return;
      }
      v30 = v16._8_8_;
      v50 = __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view11pane_layoutNtB7_16NativeThreadView16reveal_file_pane(a0,a2,a3);
      if v50 & 1 != 0 {
        __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view11pane_layoutNtB7_16NativeThreadView20persist_panel_layout(a0,v54);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v54,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
      }
      v2 = v15 as u8 - 3;
      if (v15 as u8) <= 2 {
        v2 = 2;
      }
      if 2 <= v2 { // branch-flip
        if v2 == 2 {
          v147 = CONCAT44(v79,v78) as *mut i64;
          v146 = v77;
          v148 = v80;
          v149 = v81;
          v150 = v82;
          v21 = v70;
          v139 = v71;
          v140 = v72;
          v141 = v73;
          v142 = v74;
          v143 = v75;
          v144 = v76;
          v145 = v18;
          v114 = v63;
          v115 = v64;
          v116 = v65;
          v117 = v66;
          v118 = v67;
          v9._8_8_ = v19 as u64;
          v9._0_8_ = v68 as u64;
          v119 = v69;
          v104 = ((v15 as u64) >> 0x20) as u32;
          v13 = v15 as i32;
          v106 = ((v20 as u64) >> 0x20) as u32;
          v105 = v20 as u32;
          v108 = ((v57 as u64) >> 0x20) as u32;
          v107 = SUB84(v57,0);
          v111 = ((v58 as u64) >> 0x28) as [u8; 3];
          v110 = ((v58 as u64) >> 8) as i32;
          v109 = v58 as u8;
          v113._8_8_ = v62 as u64;
          v113._0_8_ = v61 as u64;
          v112._8_8_ = v60 as u64;
          v112._0_8_ = v59 as u64;
          v151._0_8_ = v83;
          v154 = SUB164(v84,0xc);
          v153 = SUB164(v84,8);
          v152 = SUB164(v84,4);
          v29 = SUB164(v84,0);
          v156 = ((v85 as u64) >> 0x20) as u32;
          v155 = v85 as u32;
          __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView28create_ephemeral_buffer_item(&mut v14,*((a0 + 0x3178) as *mut u64),&mut v21,&mut v13,v28,&mut v29,a2,a3);
          memcpy(v16,&mut v14,0x168);
          v22._0_16_ = v135._0_16_;
          v158._0_16_ = v136._0_16_;
          v178 = &mut v30;
          v11[0xf] = 0;
          v11._0_15_ = v3._1_15_;
          v3._0_16_ = v11._0_16_ << 8;
          v123 = ((v16 as u64) >> 0x20) as u32;
          v14 = v16 as i32;
          v126 = ((v3 as u64) >> 0x20) as u32;
          v125 = SUB84(v3,0);
          v17 = v55;
          v124 = v12;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v54,v48,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v14,0x10950b248);
          if v3[0] & 1 == 0 {
            /* kuna: unstructured goto to label_1004474bc */ panic!("kuna: unstructured goto to label_1004474bc");
          }
          if v16._0_8_ as *mut *const () != 0x2 as *mut *const () {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs6GMvA002GQE_4pane10OpenBufferECs8hsSsqM5tuH_9delta_app(v16);
          }
          v10._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v54 + 0x28,v22._0_4_,v22._4_4_);
          if (SUB168(v10._0_16_,0) != 0 && ((**((SUB168(v10._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v14), CONCAT44(v124,v17) == -0xc1040e2e837e64d && CONCAT44(v123,v14) == 0x752fbe3d67108bf1)) {
            __RNvXsg_CsjU9zNRQX3kr_7editor6NtB5_6EditorNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(v37,SUB168(v10._0_16_,0),v54);
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v22);
            v49 = v22._8_8_ as *mut *const ();
            /* kuna: unstructured goto to label_100446ff4 */ panic!("kuna: unstructured goto to label_100446ff4");
          }
          /* kuna: unstructured goto to label_1004474f8 */ panic!("kuna: unstructured goto to label_1004474f8");
        }
        v175 = v71;
        v43 = v72;
        v44 = v73;
        v176 = v74;
        v177 = v75;
        v45 = v64;
        v170 = v65;
        v171 = v68;
        v172 = v19;
        v173 = v69;
        v174 = v70;
        v167._8_8_ = v59 as u64;
        v167._0_8_ = v58;
        v16._8_8_ = v57 as u64;
        v16._0_8_ = v20;
        v4._8_8_ = v61 as u64;
        v4._0_8_ = v60 as u64;
        v168 = v62;
        v169 = v63;
        if v87 == 0x2 {
          /* kuna: unstructured goto to label_1004474e0 */ panic!("kuna: unstructured goto to label_1004474e0");
        }
        v39 = v86;
        v159 = v87;
        v160 = CONCAT17(v89,v88);
        v161 = CONCAT17(v91,v90);
        v162 = CONCAT17(v93,v92);
        v163 = v94;
        v165 = v96;
        v164 = v95;
        v166 = v97;
        v28._8_8_ = v98;
        v28._0_8_ = v35 as u64;
        v151._8_8_ = v100;
        v151._0_8_ = v99 as u64;
        v14 = 0;
        v104 = ((&mut v21 as u64) >> 0x20) as u32;
        v13 = &mut v21 as i32;
        v106 = ((v28 as u64) >> 0x20) as u32;
        v105 = v28 as u32;
        v108 = ((&mut v14 as u64) >> 0x20) as u32;
        v107 = SUB84(&mut v14,0);
        v21 = a2;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v54,v28,_delta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x26,&mut v13,0x10950def8);
        if v14 == 0 {
          /* kuna: unstructured goto to label_1004474bc */ panic!("kuna: unstructured goto to label_1004474bc");
        }
        v29 = v14;
        v153 = v17;
        v152 = v123;
        v154 = v124;
        v157 = v127;
        v156 = v126;
        v155 = v125;
        v10._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v54 + 0x28,v14,v123);
        v47 = SUB168(v10._0_16_,0);
        if (v47 != 0 && ((**((SUB168(v10._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v14), CONCAT44(v124,v17) == -0x6fbeef4515a6d17 && CONCAT44(v123,v14) == 0x75edf46a7e7832b1)) {
          v10._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v54 + 0x28,*((v47 + 0x1488) as *mut u32),*((v47 + 0x148c) as *mut u32));
          if (SUB168(v10._0_16_,0) == 0 || ((**((SUB168(v10._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v14), CONCAT44(v124,v17) != 0x882ba23dc1d0bb || CONCAT44(v123,v14) != 0x3c1063ddb4a9fd19)) {
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x2b,0x10956fe30); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          __RNvXs0_NtCs5yj3heXl1W2_12delta_common14thread_surfaceNtB5_13ThreadSurfaceNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(v22,SUB168(v10._0_16_,0),v54);
          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,&mut v29);
          __RNvMs1_NtCs8hsSsqM5tuH_9delta_app18native_thread_viewNtB5_16NativeThreadView18track_subagent_tab(a0,v30,&mut v39,&mut v14,a2,a3);
          v106 = v154;
          v105 = v153;
          v104 = v152;
          v13 = v29;
          v111 = ((v157 as u64) >> 0x28) as [u8; 3];
          v110 = ((v157 as u64) >> 8) as i32;
          v109 = v157 as u8;
          v108 = v156;
          v107 = v155;
          v112._8_8_ = 0x107398719;
          v112._0_8_ = __RINvNtNtCsknDSj2gI8Pz_4gpui4view8any_view6renderNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewEBO_ as u64;
          v113._0_8_ = 0x26;
          __RNvXs7_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,v22);
          __RNvMs5_Cs6GMvA002GQE_4paneNtB5_18OpenSubagentThread16with_thread_view(&mut v17,v16,&mut v13,&mut v21);
          v123 = ((&mut v30 as u64) >> 0x20) as u32;
          v14 = &mut v30 as i32;
          v21 = (v21 as u64 & 0xffffffffffffff00) as *mut *const ();
          v104 = ((&mut v14 as u64) >> 0x20) as u32;
          v13 = &mut v14 as i32;
          v108 = ((&mut v21 as u64) >> 0x20) as u32;
          v107 = SUB84(&mut v21,0);
          v105 = v55;
          v106 = v12;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v54,v48,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v13,0x10950b270);
          if v21 as u64 & 1 != 0 {
            if v133 != 0x2 {
              __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v17);
              v48 = CONCAT44(v126,v125);
              if v48 != -1 {
                v47 = *((v48 + 8) as *mut i64);
                *((v48 + 8) as *mut i64) = v47 + -1;
                LORelease();
                if v47 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,0x50,8);
                }
              }
              __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v40);
              v48 = *v41[0];
              *v41[0] = v48 + -1;
              LORelease();
              if v48 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(v41);
              }
              if 0x19 <= (v128 as u8) {
                v48 = *v42;
                *v42 = v48 + -1;
                LORelease();
                if v48 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v42);
                }
              }
            }
            __RNvMs1_NtCs8hsSsqM5tuH_9delta_app18native_thread_viewNtB5_16NativeThreadView29reconcile_active_subagent_tab(a0,a3);
            *((a0 + 0x3441) as *mut u8) = 1;
            v37._0_16_ = v22._0_16_;
            v101._0_16_ = v158._0_16_;
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v28);
            if v28._8_8_ != -1 {
              v48 = *((v28._8_8_ + 8) as *mut i64);
              *((v28._8_8_ + 8) as *mut i64) = v48 + -1;
              LORelease();
              if v48 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28._8_8_,0x50,8);
              }
            }
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v16);
            if v16._8_8_ != -1 {
              v48 = *((v16._8_8_ + 8) as *mut i64);
              *((v16._8_8_ + 8) as *mut i64) = v48 + -1;
              LORelease();
              if v48 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16._8_8_,0x50,8);
              }
            }
            __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v43);
            v48 = *v44;
            *v44 = v48 + -1;
            LORelease();
            if v48 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v44);
            }
            if 0x19 <= (v169 as u8) {
              v48 = *v45;
              *v45 = v48 + -1;
              LORelease();
              if v48 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v45);
              }
            }
            __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(v37,a2,v54);
            __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v37);
            v48 = *(v37._8_8_ as *mut i64);
            *(v37._8_8_ as *mut i64) = v48 + -1;
            LORelease();
            if v48 != 1 {
              return;
            }
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(v37 as u64 | 8);
            return;
          }
          /* kuna: unstructured goto to label_1004474bc */ panic!("kuna: unstructured goto to label_1004474bc");
        }
      }
      else {
        if v2 != 0 { // branch-flip
          v146 = v67;
          v147 = v68;
          v148 = v19;
          v149 = v69;
          v150 = v70;
          v21 = v59;
          v139 = v60;
          v140 = v61;
          v141 = v62;
          v142 = v63;
          v143 = v64;
          v144 = v65;
          v145 = v66;
          v27 = *(*v56 as *mut *mut *const ());
          v102 = *((*v56 as i64 + 8) as *mut *mut *const ());
          v3._8_8_ = v57 as u64;
          v3._0_8_ = v20;
          v103 = v58;
          v28._0_8_ = v71 as u64;
          v28._8_8_ = v72 as u64;
          v151._0_8_ = v73 as u64;
          v152 = ((v74 as u64) >> 0x20) as u32;
          v29 = v74 as i32;
          v154 = ((v75 as u64) >> 0x20) as u32;
          v153 = v75 as u32;
          v156 = ((v76 as u64) >> 0x20) as u32;
          v155 = SUB84(v76,0);
          v16._0_16_ = *v56;
          __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread8worktree(&mut v14,a0,v16);
          if v17 as u8 != 0x2 {
            v112._4_4_ = v124;
            v112._0_4_ = v17;
            v112._12_4_ = v126;
            v112._8_4_ = v125;
            v111 = ((v123 as u32) >> 8) as [u8; 3];
            v110 = (CONCAT44(v123,v14) >> 8) as i32;
            v109 = v14 as u8;
            v113._8_8_ = v23 as u64;
            v113._0_8_ = v127;
            v114 = v24;
            v120 = v27;
            v121 = v102;
            v115 = v25;
            v106 = SUB164(v3._0_16_,0xc);
            v105 = SUB164(v3._0_16_,8);
            v104 = SUB164(v3._0_16_,4);
            v13 = SUB164(v3._0_16_,0);
            v108 = ((v103 as u64) >> 0x20) as u32;
            v107 = v103 as u32;
            v118 = v151._0_8_ as *mut *const ();
            v116 = v28._0_8_ as *mut *const ();
            v117 = v28._8_8_ as *mut *const ();
            v9._4_4_ = v152;
            v9._0_4_ = v29;
            v9._8_4_ = v153;
            v9._12_4_ = v154;
            v119 = CONCAT44(v156,v155) as *mut *const ();
            v122 = v78 as u8;
            __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView25create_worktree_file_item(&mut v14,a0,&mut v21,&mut v13,v78._1_3_ as u64,a2,a3);
            memcpy(v16,&mut v14,0x1a0);
            v22._0_16_ = v137._0_16_;
            v158._0_16_ = v138._0_16_;
            v179 = &mut v30;
            v38 = 0;
            v123 = ((v16 as u64) >> 0x20) as u32;
            v14 = v16 as i32;
            v126 = ((&mut v38 as u64) >> 0x20) as u32;
            v125 = SUB84(&mut v38,0);
            v17 = v55;
            v124 = v12;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v54,v48,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v14,0x10950b220);
            if v38 & 1 != 0 {
              if v16._0_8_ as *mut *const () != 0xffffffffffffffff as *mut *const () {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs6GMvA002GQE_4pane8OpenFileECs8hsSsqM5tuH_9delta_app(v16);
              }
              v10._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v54 + 0x28,v22._0_4_,v22._4_4_);
              if (SUB168(v10._0_16_,0) != 0 && ((**((SUB168(v10._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v14), CONCAT44(v124,v17) == -0xc1040e2e837e64d && CONCAT44(v123,v14) == 0x752fbe3d67108bf1)) {
                __RNvXsg_CsjU9zNRQX3kr_7editor6NtB5_6EditorNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(v37,SUB168(v10._0_16_,0),v54);
                __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v22);
                v49 = v22._8_8_ as *mut *const ();
                /* kuna: unstructured goto to label_100446ff4 */ panic!("kuna: unstructured goto to label_100446ff4");
              }
              /* kuna: unstructured goto to label_1004474f8 */ panic!("kuna: unstructured goto to label_1004474f8");
            }
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10950a9e8); // crossjump-dupe
          }
        }
        else {
          v21 = v65;
          v139 = v66;
          v140 = v67;
          v141 = v68;
          v3._8_8_ = v57 as u64;
          v3._0_8_ = v20;
          v27 = v19;
          v102 = v69;
          v103 = v58;
          v151._0_8_ = v61 as u64;
          v154 = ((v63 as u64) >> 0x20) as u32;
          v153 = v63 as u32;
          v152 = ((v62 as u64) >> 0x20) as u32;
          v29 = v62 as i32;
          v156 = ((v64 as u64) >> 0x20) as u32;
          v155 = SUB84(v64,0);
          v22[0] = 1;
          v14 = 0;
          v16._8_8_ = &mut v21 as u64;
          v16._0_8_ = v22 as u64;
          v167._0_8_ = &mut v14 as u64;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v54,&mut v21,_pane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x1d,v16,0x10950d778);
          if v14 != 0 {
            v13 = v14;
            v105 = v17;
            v104 = v123;
            v106 = v124;
            v111 = ((v127 as u64) >> 0x28) as [u8; 3];
            v110 = ((v127 as u64) >> 8) as i32;
            v109 = v127 as u8;
            v108 = v126;
            v107 = v125;
            __RNvMNtCs6GMvA002GQE_4pane10image_fileNtB2_9OpenImage3new(&mut v14,&mut v13,&mut v27,v3,v28,&mut v29,v54);
            v134 = &mut v30;
            v167[8] = 2;
            v22._8_8_ = v48;
            v22._0_8_ = &mut v14 as u64;
            v158._0_8_ = v16 as u64;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v54,v48,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,v22,0x10950afc8);
            if v167[8] != 0x2 {
              v37._0_16_ = v16._0_16_;
              v101._0_16_ = v167._0_16_;
              if CONCAT44(v123,v14) != 2 {
                __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v31);
                if v132 != -1 {
                  v48 = *((v132 + 8) as *mut i64);
                  *((v132 + 8) as *mut i64) = v48 + -1;
                  LORelease();
                  if v48 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v132,0x50,8);
                  }
                }
                if CONCAT44(v123,v14) != 0 {
                  __RNvXs1_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12SubscriptionNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v17);
                  v48 = CONCAT44(v124,v17);
                  if v48 != 0 {
                    v8 = CONCAT44(v126,v125) as *mut u64;
                    if *v8 as *mut *const () != core::ptr::null_mut__ {
                      (*(*v8 as *mut *const ()))(v48);
                    }
                    if v8[1] != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v8[1],v8[2]);
                    }
                  }
                }
                __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v25);
                v48 = *v32;
                *v32 = v48 + -1;
                LORelease();
                if v48 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v32);
                }
                if v127 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v127,1);
                }
                if 0x19 <= (v129 as u8) {
                  v49 = *v33;
                  *v33 = &mut v49[-1];
                  LORelease();
                  if v49 == 0x1 as *mut *const () {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v33);
                  }
                }
                if 0x19 <= (v131 as u8) {
                  v48 = *v34[0];
                  *v34[0] = v48 + -1;
                  LORelease();
                  if v48 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v34);
                  }
                }
              }
              __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v21);
              v49 = v139;
// label_100446ff4:
              if v49 != 0xffffffffffffffff as *mut *const () {
                v48 = *(&mut v49[8] as *mut i64);
                *(&mut v49[8] as *mut i64) = v48 + -1;
                LORelease();
                if v48 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,0x50,8);
                }
              }
              __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(v37,a2,v54);
              __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v37);
              v48 = *(v37._8_8_ as *mut i64);
              *(v37._8_8_ as *mut i64) = v48 + -1;
              LORelease();
              if v48 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(v37 as u64 | 8);
              }
              if v87 == 0x2 {
                return;
              }
              __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v35);
              if v98 == -1 {
                return;
              }
              v48 = *((v98 + 8) as *mut i64);
              *((v98 + 8) as *mut i64) = v48 + -1;
              LORelease();
              if v48 != 1 {
                return;
              }
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,0x50,8);
              return;
            }
          }
// label_1004474bc:
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10950a9e8);
        }
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_the_worktree_was_validated_before_splittingthe_subagent_view_was_validated_before_splittingno_loaded_worktree_matches_the_comment_s_fileopen_in_zedOpen_in_ZedDelta_worktree_unavailable_,0x2b,0x109516658);
// label_1004474e0:
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_the_subagent_view_was_validated_before_splittingno_loaded_worktree_matches_the_comment_s_fileopen_in_zedOpen_in_ZedDelta_worktree_unavailable_,0x30,0x109516670);
// label_1004474f8:
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_editor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0xf,0x109507858);
      }
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_delta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x26,0x109507858);
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x2b,0x10956fe30);
    }
    if dat_109a3e0f8 <= 1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs6GMvA002GQE_4pane14PaneItemSourceECs8hsSsqM5tuH_9delta_app(&mut v15);
      return;
    }
    v16._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCsbDOmPPY3Dh7_4path8rel_path10RelPathBufNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app as u64;
    v16._0_8_ = &mut v21 as u64;
    v167._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app as u64;
    v167._0_8_ = v22 as u64;
    v104 = 0;
    v13 = 0;
    v33 = v16 as *mut *mut *const ();
    v129 = 0x109350815;
    v126 = ((dat_107397590 as u64) >> 0x20) as u32;
    v125 = dat_107397590 as u32;
    v42 = dat_107397cf8;
    v130 = &mut v13 as *mut *const ();
  }
  v131 = 0x10953c088;
  v128 = 0x23;
  v32 = 0x107398233 as *mut i64;
  v23 = _crates_delta_src_native_thread_view_pane_rs_;
  v124 = 1;
  v17 = 0x7398233;
  v123 = 0;
  v14 = 0;
  v127 = dat_107397598;
  v24 = dat_106fe70b0;
  v25 = dat_106fe70b8;
  __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v36,&mut v14);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs6GMvA002GQE_4pane14PaneItemSourceECs8hsSsqM5tuH_9delta_app(&mut v15);
  return;
// label_100446b44:
  v16._0_16_ = *((v53 + 0x18) as *mut [u8; 16]);
  v167._0_16_ = *((v53 + 0x28) as *mut [u8; 16]);
  v4._0_16_ = *((v53 + 0x38) as *mut [u8; 16]);
  v168 = *((v53 + 0x48) as *mut *mut i64);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v32,v53 + 0x50);
  v25 = v168;
  v86 = v16._0_8_ as *mut *const ();
  v97 = v168;
  v35 = v32;
  v98 = v128;
  v99 = v42;
  v100 = v129;
  v88 = SUB167(v16._0_16_,9);
  v87 = SUB161(v16._0_16_,8);
  v90 = SUB167(v167._0_16_,1);
  v89 = SUB161(v167._0_16_,0);
  v92 = SUB167(v167._0_16_,9);
  v91 = SUB161(v167._0_16_,8);
  v94 = SUB167(v4._0_16_,1);
  v93 = SUB161(v4._0_16_,0);
  v96 = SUB167(v4._0_16_,9);
  v95 = SUB161(v4._0_16_,8);
  /* kuna: unstructured goto to label_1004466bc */ panic!("kuna: unstructured goto to label_1004466bc");
}