// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100463430
// Symbol: __RNvMs_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view14worktree_stripNtB4_13WorktreeStrip22render_worktree_button
// Demangled: <delta_app::native_thread_view::worktree_strip::WorktreeStrip>::render_worktree_button

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view14worktree_stripNtB4_13WorktreeStrip22render_worktree_button(mut a0: u64, mut a1: i64, mut a2: *mut [u8; 16], mut a3: u8, mut a4: *mut u64) // return-dupe x4
{
  let mut v1: *mut u64; // stack - 0x2538 | stack - 0x5378 | stack - 0x53b8 | x20 | x26 | x28
  let mut v2: u8; // stack - 0x2540 | stack - 0x3e40 | w23 | w8
  let mut v3: u8; // stack - 0x5378 | w20 | w8
  let mut v4: u64; // tmp
  let mut v5: u8; // stack - 0x631
  let mut v6: [u8; 16]; // q0 | stack - 0x3e0f | stack - 0x3e10 | stack - 0x660
  let mut v7: [u8; 16]; // q0 | stack - 0x2537 | stack - 0x2538 | stack - 0x253f | stack - 0x2540 | stack - 0x3e10
  let mut v8: [u8; 16]; // q0 | stack - 0x2537 | stack - 0x2538 | stack - 0x253f | stack - 0x2540 | stack - 0x3798
  let mut v9: [u8; 16]; // q0 | stack - 0x2537 | stack - 0x2538 | stack - 0x253f | stack - 0x2540 | stack - 0x2b90
  let mut v10: [u8; 16]; // q0 | stack - 0x2537 | stack - 0x2538 | stack - 0x253f | stack - 0x2540 | stack - 0x660 | stack - 0xa0
  let mut v11: [u8; 16]; // q0 | stack - 0x2537 | stack - 0x2538 | stack - 0x253f | stack - 0x2540 | stack - 0x25d0
  let mut v12: [u8; 15]; // d0 | stack - 0x10d8 | stack - 0x10e0 | stack - 0x2537 | stack - 0x3e0f | stack - 0x638
  let mut v13: [u8; 16]; // q0 | stack - 0x1fa0 | stack - 0xba7 | stack - 0xbaf | stack - 0xbb0
  let mut v14: [u8; 16]; // q1 | stack - 0x2570
  let mut v15: u8; // stack - 0x2540 | stack - 0x5380 | w8
  let mut v16: u64; // stack - 0x3e70 | x27
  let mut v17: [u8; 7]; // stack - 0x253f
  let mut v18: [u8; 7]; // stack - 0x2537
  let mut v19: i64; // d0 | stack - 0x5360
  let mut v20: [u8; 16]; // q1 | stack - 0x5330
  let mut v21: [u8; 672]; // stack - 0x5310
  let mut v22: u8; // stack - 0x2540 | stack - 0x3e10 | stack - 0x5380 | w8
  let mut v23: [i64; 9]; // stack - 0x3ee0 | stack - 0x53a8 | x19 | x25
  let mut v24: u64; // d0 | stack - 0x3e60
  let mut v25: u64; // d0 | stack - 0x25b0
  let mut v26: u8; // stack - 0x2540 | stack - 0x3e40 | w23 | w9
  let mut v27: u64; // stack - 0x63f | stack - 0x640
  let mut v28: u8; // stack - 0x2540 | stack - 0x3e10 | w8
  let mut v29: i64; // stack - 0x3df0 | x1
  let mut v30: [u8; 32]; // stack - 0x3dd8
  let mut v31: [u8; 24]; // stack - 0x3d78
  let mut v32: [u8; 1328]; // stack - 0x3d48
  let mut v33: [u8; 1016]; // stack - 0x3660
  let mut v34: [u8; 104]; // stack - 0x3198
  let mut v35: [u8; 1016]; // stack - 0x3130
  let mut v36: u64; // d0 | stack - 0x10e0
  let mut v37: [u8; 104]; // stack - 0xc18
  let mut v38: [u8; 8]; // stack - 0xb90
  let mut v39: [u8; 104]; // stack - 0x6c8
  let mut v40: [u8; 1336]; // stack - 0x2b70
  let mut v41: *mut [u8; 16]; // d0 | stack - 0xb78 | x0 | x23 | x8
  let mut v42: [u8; 16]; // q0 | stack - 0x36d8 | stack - 0x36e8 | stack - 0x36f8
  let mut v43: *mut i64; // q1 | stack - 0x608 | x0 | x22 | x8
  let mut v44: *mut u64; // stack - 0x3e18 | x19
  let mut v45: [u8; 16]; // q0 | stack - 0x1100
  let mut v46: i64; // d0 | stack - 0x3e80 | tmp_ldxn | x0 | x11 | x19 | x24 | x8 | x9
  let mut v47: *mut [u8; 16]; // x0 | x24
  let mut v48: *mut u64; // x0
  let mut v49: u64; // d0 | stack - 0x2540 | stack - 0x3de8 | stack - 0x3e88 | x0 | x25
  let mut v50: *mut [u8; 16]; // d0 | stack - 0x3e90 | stack - 0xb78 | x0 | x23 | x24
  let mut v51: *mut u8; // stack - 0x2540 | stack - 0x53b0 | x0 | x22
  let mut v52: u64; // stack - 0x3e78 | x1 | x26
  let mut v53: u32; // stack - 0x3db8 | w22 | w8 | w9
  let mut v54: *mut i64; // x8
  let mut v55: u32; // w26 | w9
  let mut v56: u64; // d0 | x11 | x12 | x9
  let mut v57: u64; // x0 | x1 | x12 | x24 | x3 | x8 | x9
  let mut v58: u64; // x9
  let mut v59: u8; // stack - 0x2538 | stack - 0x53bc | w10 | w8
  let mut v60: i64; // d0 | x10 | x8
  let mut v61: i64; // x10
  let mut v62: u64; // x10
  let mut v63: u64; // stack - 0x1f78 | stack - 0x37b8 | stack - 0x5368 | stack - 0x638 | x10 | x11 | x8 | x9
  let mut v64: u64; // d0 | x10 | x11
  let mut v65: *mut i64; // q1 | stack - 0x608 | x0 | x13 | x22 | x8
  let mut v66: i64; // x13
  let mut v67: u8; // b9 | d9 | h9 | s9 | w19
  let mut v68: *mut u64; // stack - 0x3e18 | x19
  let mut v69: *mut u64; // stack - 0x5378 | x20 | x28
  let mut v70: u32; // stack - 0x1fc0 | stack - 0x25f0 | stack - 0xc0 | w22
  let mut v71: *mut u8; // stack - 0x2540 | stack - 0x53b0 | x0 | x22
  let mut v72: i64; // stack - 0x5390 | tmp_ldxn | x26 | x8 | x9
  let mut v73: *mut u64; // stack - 0x2538 | stack - 0x53b8 | x26 | x28
  let mut v74: *mut u64; // x27
  let mut v75: *mut u64; // x20 | x28
  let mut v76: [u8; 16]; // d0 | q0
  let mut v77: [u8; 16]; // d0 | q0
  let mut v78: [u8; 16]; // d0 | q0
  let mut v79: [u8; 16]; // d1 | q0 | q1 | stack - 0x2540 | stack - 0x5340 | x1:x0
  let mut v80: [u8; 16]; // d1 | q1
  let mut v81: i64; // d8
  let mut v82: *mut u64; // stack - 0x2538 | stack - 0x53b8 | x26 | x28 | x8
  let mut v83: *mut u8; // stack - 0x2540 | stack - 0x53b0 | x22 | x9
  let mut v84: i64; // stack - 0x3ee0 | stack - 0x53a8 | x19 | x25
  let mut v85: *mut u64; // stack - 0x3e20 | stack - 0x53a0 | stack - 0x5f8 | x8 | x9
  let mut v86: u8; // stack - 0x5384 | w8
  let mut v87: u32; // stack - 0x536c | w23
  let mut v88: i64; // q0 | stack - 0x5358
  let mut v89: i64; // d1 | stack - 0x5350
  let mut v90: i64; // q1 | stack - 0x5348
  let mut v91: [u8; 16]; // d0 | q0 | stack - 0x2540 | stack - 0x5340
  let mut v92: i64; // d0 | stack - 0x5320
  let mut v93: i64; // q0 | stack - 0x5318
  let mut v94: u64; // stack - 0x5070
  let mut v95: [u8; 16]; // q0 | stack - 0x3ef0
  let mut v96: i64; // stack - 0x3e98 | x8
  let mut v97: *mut [u8; 16]; // stack - 0x3e90 | x24
  let mut v98: u64; // stack - 0x3e88 | x25
  let mut v99: i64; // stack - 0x3e80 | x19 | x9
  let mut v100: u64; // stack - 0x3e78 | x26
  let mut v101: u64; // stack - 0x3e70 | x27
  let mut v102: [u8; 7]; // stack - 0x2537 | stack - 0x3e58
  let mut v103: u8; // stack - 0x2530 | stack - 0x3e51
  let mut v104: [u8; 7]; // stack - 0x252f | stack - 0x3e50
  let mut v105: [u8; 7]; // stack - 0x253f | stack - 0x3e3f
  let mut v106: u8; // stack - 0x2538 | stack - 0x3e38
  let mut v107: [u8; 7]; // stack - 0x2537 | stack - 0x3e37
  let mut v108: u8; // stack - 0x2530 | stack - 0x3e30
  let mut v109: [u8; 7]; // stack - 0x252f | stack - 0x3e2f
  let mut v110: *mut u64; // stack - 0x3e20 | stack - 0x53a0 | x9
  let mut v111: u8; // stack - 0x10d1 | stack - 0x2530 | stack - 0x3e00 | stack - 0x631 | w8
  let mut v112: [u8; 7]; // stack - 0x10d0 | stack - 0x252f | stack - 0x3dff | x8
  let mut v113: u64; // stack - 0x3de8 | x25
  let mut v114: u64; // stack - 0x3de0
  let mut v115: u32; // stack - 0x3db8 | w22 | w8 | w9
  let mut v116: u32; // stack - 0x3d90
  let mut v117: u64; // d0 | stack - 0x3d60
  let mut v118: [u8; 7]; // stack - 0x3d58
  let mut v119: u8; // stack - 0x2530 | stack - 0x3d51
  let mut v120: [u8; 7]; // stack - 0x252f | stack - 0x3d50
  let mut v121: u64; // stack - 0x3818
  let mut v122: u64; // stack - 0x3808
  let mut v123: u64; // stack - 0x3800
  let mut v124: u64; // stack - 0x37f8
  let mut v125: u32; // stack - 0x37f0
  let mut v126: u32; // stack - 0x37e8
  let mut v127: u8; // stack - 0x37c8
  let mut v128: u8; // stack - 0x37c0
  let mut v129: u64; // stack - 0x1f78 | stack - 0x37b8 | stack - 0x5368 | stack - 0x638 | x10 | x11 | x8 | x9
  let mut v130: u8; // stack - 0x37b0
  let mut v131: u64; // stack - 0x37a8
  let mut v132: u64; // stack - 0x37a0
  let mut v133: u64; // stack - 0x3788 | x8
  let mut v134: u8; // stack - 0x3780
  let mut v135: u8; // stack - 0x3768
  let mut v136: u8; // stack - 0x3750
  let mut v137: u64; // stack - 0x3738
  let mut v138: u64; // stack - 0x3728
  let mut v139: u64; // stack - 0x3718
  let mut v140: u64; // stack - 0x3708
  let mut v141: [u8; 16]; // q0 | stack - 0x36d8 | stack - 0x36e8 | stack - 0x36f8
  let mut v142: [u8; 16]; // q0 | stack - 0x36d8 | stack - 0x36e8 | stack - 0x36f8
  let mut v143: u64; // stack - 0x36c8
  let mut v144: u32; // stack - 0x36c0
  let mut v145: u32; // stack - 0x36ac
  let mut v146: u32; // stack - 0x3698
  let mut v147: u8; // stack - 0x3694
  let mut v148: u16; // stack - 0x3680
  let mut v149: u8; // stack - 0x366c
  let mut v150: u32; // s0 | stack - 0x366b
  let mut v151: u8; // stack - 0x3667
  let mut v152: u8; // stack - 0x3666
  let mut v153: u8; // stack - 0x3665
  let mut v154: i64; // stack - 0x3268 | x8
  let mut v155: i64; // stack - 0x2d38 | x8
  let mut v156: u32; // stack - 0x2bf0
  let mut v157: u32; // stack - 0x2bb0 | w26
  let mut v158: u64; // stack - 0x2b80 | x8
  let mut v159: u8; // stack - 0x2b78
  let mut v160: u64; // stack - 0x2638
  let mut v161: u32; // stack - 0x2630
  let mut v162: u32; // stack - 0x1fc0 | stack - 0x25f0 | stack - 0xc0 | w22
  let mut v163: u64; // stack - 0x25c0 | x8
  let mut v164: u8; // stack - 0x25b8
  let mut v165: u64; // q0 | stack - 0x25a8
  let mut v166: u64; // d1 | stack - 0x25a0
  let mut v167: u64; // q1 | stack - 0x2598 | stack - 0x628
  let mut v168: u64; // d0 | stack - 0x2590 | stack - 0x620
  let mut v169: *mut u8; // q0 | stack - 0x2588 | stack - 0x618
  let mut v170: u64; // d1 | stack - 0x2580 | stack - 0x610
  let mut v171: *mut i64; // q1 | stack - 0x2578 | stack - 0x608 | x0 | x22
  let mut v172: u64; // d0 | stack - 0x2560 | stack - 0x5f0
  let mut v173: u64; // q0 | stack - 0x2558 | stack - 0x5e8
  let mut v174: u32; // stack - 0x2550
  let mut v175: u32; // stack - 0x254c
  let mut v176: u32; // stack - 0x2548
  let mut v177: u8; // stack - 0x2544
  let mut v178: u8; // stack - 0x2543
  let mut v179: u16; // stack - 0x2542
  let mut v180: [u8; 7]; // stack - 0x253f
  let mut v181: u8; // stack - 0x2538
  let mut v182: [u8; 7]; // stack - 0x2537 | stack - 0x3e58 | stack - 0x638
  let mut v183: u8; // stack - 0x2530 | stack - 0x3e51 | stack - 0x631 | w8
  let mut v184: [u8; 7]; // stack - 0x252f | stack - 0x3e50 | x8
  let mut v185: *mut *const (); // stack - 0x2528
  let mut v186: *mut u8; // stack - 0x2520 | x9
  let mut v187: *mut *const (); // stack - 0x2518
  let mut v188: u32; // stack - 0x2000
  let mut v189: u32; // stack - 0x1fc0 | stack - 0x25f0 | stack - 0xc0 | w22
  let mut v190: u64; // stack - 0x1f90 | x8
  let mut v191: u8; // stack - 0x1f88
  let mut v192: u8; // stack - 0x1f80
  let mut v193: u64; // stack - 0x1f78 | stack - 0x37b8 | stack - 0x5368 | stack - 0x638 | x10 | x11 | x8 | x9
  let mut v194: u8; // stack - 0x1f70
  let mut v195: u64; // stack - 0x1f68
  let mut v196: u64; // stack - 0x1f60
  let mut v197: u64; // stack - 0x1f58
  let mut v198: u64; // stack - 0x1f50
  let mut v199: u64; // stack - 0x1f48
  let mut v200: u64; // d0 | stack - 0x1f40 | stack - 0xb88
  let mut v201: u64; // q0 | stack - 0x1f38 | stack - 0xb80
  let mut v202: *mut [u8; 16]; // d0 | stack - 0x1f30 | stack - 0xb78 | x0 | x23
  let mut v203: u64; // stack - 0x1f28
  let mut v204: u64; // stack - 0x1f20 | x8
  let mut v205: u64; // stack - 0x1f18
  let mut v206: [u8; 16]; // q0 | stack - 0x1100 | stack - 0x1120
  let mut v207: u64; // stack - 0x10f0 | stack - 0x1110 | x8
  let mut v208: u64; // stack - 0x10f0 | x8
  let mut v209: [u8; 7]; // stack - 0x10d8 | stack - 0x2537 | stack - 0x638
  let mut v210: u8; // stack - 0x10d1 | stack - 0x2530 | stack - 0x631 | w8
  let mut v211: [u8; 7]; // stack - 0x10d0 | stack - 0x252f | x8
  let mut v212: u8; // stack - 0x3e40 | stack - 0xbb0 | w23
  let mut v213: u64; // d0 | stack - 0xbaf
  let mut v214: [u8; 7]; // stack - 0x3e37 | stack - 0xba7
  let mut v215: u8; // stack - 0x3e30 | stack - 0xba0
  let mut v216: [u8; 7]; // stack - 0x3e2f | stack - 0xb9f
  let mut v217: u64; // d0 | stack - 0xb88
  let mut v218: u64; // q0 | stack - 0xb80
  let mut v219: u64; // stack - 0xb70
  let mut v220: u8; // stack - 0xb68
  let mut v221: [u8; 7]; // stack - 0xb67
  let mut v222: u64; // stack - 0x650 | x8
  let mut v223: [u8; 7]; // stack - 0x2537 | stack - 0x638
  let mut v224: u8; // stack - 0x2530 | stack - 0x631
  let mut v225: u8; // stack - 0x630
  let mut v226: [u8; 6]; // stack - 0x62f
  let mut v227: u8; // stack - 0x629
  let mut v228: u64; // q1 | stack - 0x628
  let mut v229: u64; // d0 | stack - 0x620
  let mut v230: *mut u8; // q0 | stack - 0x618 | x0 | x22
  let mut v231: u64; // d1 | stack - 0x610
  let mut v232: u64; // stack - 0x600
  let mut v233: *mut u64; // stack - 0x3e20 | stack - 0x53a0 | stack - 0x5f8 | x8 | x9
  let mut v234: u64; // d0 | stack - 0x5f0
  let mut v235: u64; // q0 | stack - 0x5e8
  let mut v236: u32; // stack - 0x5e0
  let mut v237: u16; // stack - 0x5d4
  let mut v238: u8; // stack - 0x5d2
  let mut v239: u8; // stack - 0x5d1
  let mut v240: u64; // stack - 0x108
  let mut v241: u32; // stack - 0x100
  let mut v242: u32; // stack - 0x1fc0 | stack - 0x25f0 | stack - 0xc0 | w22
  let mut v243: u64; // stack - 0x650 | stack - 0x90 | x8
  let mut v244: u8; // stack - 0x88
  
  v94 = 0;
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v19,a1 + 0x1488);
  v81 = *((a1 + 0x1448) as *mut i64);
  v79._0_16_ = *((a1 + 0x1458) as *mut [u8; 16]);
  v182 = SUB167(v79._0_16_,9);
  v181 = SUB161(v79._0_16_,8);
  v180 = SUB167(v79._0_16_,1);
  v22 = SUB161(v79._0_16_,0);
  v72 = *((a1 + 0x1450) as *mut i64);
  if (v72 != -1 && (v46 = *((v72 + 8) as *mut i64), *((v72 + 8) as *mut i64) = v46 + 1, v46 < 0)) {
    (*(SoftwareBreakpoint(1,0x100464764) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v91._0_16_ = v79._0_16_;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,a1 + 0x14c8);
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v21,a1);
  v75 = *a4 as *mut u64;
  v79._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v75[5],*((a1 + 0x1468) as *mut u32),*((a1 + 0x146c) as *mut u32));
  if (SUB168(v79._0_16_,0) == 0 || ((**((SUB168(v79._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v22), CONCAT71(v182,v181) != -0x2344e38188eb87cd || CONCAT71(v180,v22) != 0x478b2f588ca61d1f)) {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_thread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x17,0x109507858); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v3 = *((SUB168(v79._0_16_,0) + 0x290a) as *mut u8);
  v95._0_16_ = a2[4];
  v71 = *(a2[3] as *mut *mut u8);
  v1 = *(&mut a2[3][8] as *mut *mut u64);
  v79._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v75[5],*((a1 + 0x1488) as *mut u32),*((a1 + 0x148c) as *mut u32));
  v50 = SUB168(v79._0_16_,0);
  if (v50 == core::ptr::null_mut__ || ((**((SUB168(v79._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v22), CONCAT71(v182,v181) != 0x2f5ef3221bcf1518 || CONCAT71(v180,v22) != 0x71717512d01fabd2)) {
    /* kuna: unstructured goto to label_100464850 */ panic!("kuna: unstructured goto to label_100464850");
  }
  v180 = ((v71 as u64) >> 8) as [u8; 7];
  v17 = v180;
  v22 = v71 as u8;
  v2 = v22;
  v182 = ((v1 as u64) >> 8) as [u8; 7];
  v18 = v182;
  v181 = SUB81(v1,0);
  v59 = v181;
  __RNvMs3_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view15worktree_mountsNtB5_14WorktreeMounts26worktree_mount_location_ui(v23,v50,&mut v22);
  if v23[0] != -2 { // branch-flip
    v46 = v99;
    if (v96 != -1 && (0 <= v99)) {
      if __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v97,v98,v100,v101) & 1 != 0 { // branch-flip
// label_100463668:
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,0x10774c036,0x41);
        v24 = CONCAT17(v181,v180);
        v102 = v182;
        v104 = v184;
        v103 = v183;
        v15 = v22;
        if v46 < 0 {
          /* kuna: unstructured goto to label_10046375c */ panic!("kuna: unstructured goto to label_10046375c");
        }
      }
      else {
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,0x10774c0b4,0x3e);
        v24 = CONCAT17(v181,v180);
      }
      v15 = v22;
      v16 = v101;
      v52 = v100;
      v49 = v98;
      v50 = v97;
      v102 = v182;
      v103 = v183;
      v104 = v184;
      if __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v97,v98,v100,v101) & 1 == 0 {
        v79._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name(v52,v16);
        v57 = ((*a2)[0] as u8) as u64;
        v46 = v57 - 0x17;
        if ((*a2)[0] as u8) <= 0x17 {
          v46 = 0;
        }
        if v46 != 0 { // branch-flip
          if v46 != 1 { // branch-flip
            v57 = *(a2[1] as *mut u64);
            v46 = *((*a2 as i64 + 8) as *mut i64) + 0x10;
          }
          else {
            v46 = *((*a2 as i64 + 8) as *mut i64);
            v57 = *(a2[1] as *mut u64);
          }
        }
        else {
          v46 = *a2 as i64 + 1;
        }
        if SUB168(v79._0_16_,0) != 0 {
          v57 = SUB168(v79._0_16_,8);
          v46 = SUB168(v79._0_16_,0);
        }
        __RNvNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view19git_worktree_picker25git_worktree_display_name(&mut v22,v50,v49,v46,v57);
        v105 = v180;
        v26 = v22;
        v107 = v182;
        v106 = v181;
        v109 = v184;
        v108 = v183;
        /* kuna: unstructured goto to label_100463764 */ panic!("kuna: unstructured goto to label_100463764");
      }
    }
    else {
      if v96 != -1 {
        /* kuna: unstructured goto to label_100463668 */ panic!("kuna: unstructured goto to label_100463668");
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,0x10774c077,0x3d);
      v24 = CONCAT17(v181,v180);
      v102 = v182;
      v104 = v184;
      v103 = v183;
      v15 = v22;
    }
  }
  else {
    v15 = 0xff;
  }
// label_10046375c:
  v26 = 0xff;
// label_100463764:
  v74 = &mut v25;
  v69 = &mut v24;
  v46 = 0;
  v63 = (v1 as u64 ^ (((v71 as i64 * 0x517cc1b727220a95) as u64) >> 0x3b | v71 as i64 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v68 = (v63 >> 0x39) as *mut u64;
  v56 = *((a1 + 0x1518) as *mut u64);
  v60 = *((a1 + 0x1510) as *mut i64);
  v5 = (v63 >> 0x38) as u8;
  v67 = v5 >> 1;
  v64 = v63 & v56;
  v79._0_8_ = *((v60 + v64) as *mut u64);
  v79._8_8_ = 0;
  v57 = CONCAT17(-((v79._0_8_ >> 0x38) as u8 == v67),CONCAT16(-((v79._0_8_ >> 0x30) as u8 == v67),CONCAT15(-((v79._0_8_ >> 0x28) as u8 == v67),CONCAT14(-((v79._0_8_ >> 0x20) as u8 == v67),CONCAT13(-((v79._0_8_ >> 0x18) as u8 == v67),CONCAT12(-((v79._0_8_ >> 0x10) as u8 == v67),CONCAT11(-((v79._0_8_ >> 8) as u8 == v67),-(v79._0_8_ as u8 == v67)))))))) & 0x8080808080808080;
  loop {
    if v57 == 0 {
// label_1004637e4:
      if NEON_umaxv(CONCAT17(-(SUB161(v79._0_16_,7) == 0xff),CONCAT16(-(SUB161(v79._0_16_,6) == 0xff),CONCAT15(-(SUB161(v79._0_16_,5) == 0xff),CONCAT14(-(SUB161(v79._0_16_,4) == 0xff),CONCAT13(-(SUB161(v79._0_16_,3) == 0xff),CONCAT12(-(SUB161(v79._0_16_,2) == 0xff),CONCAT11(-(SUB161(v79._0_16_,1) == 0xff),-(SUB161(v79._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
        /* kuna: unstructured goto to label_1004637f4 */ panic!("kuna: unstructured goto to label_1004637f4");
      }
      if *((a1 + 0x1520) as *mut i64) != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
        if v47 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100463834 */ panic!("kuna: unstructured goto to label_100463834");
        }
// label_1004647ec:
        v48 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40) as *mut u64;
        v65 = v54;
        v57 = v58;
        v64 = v62;
      }
      else {
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view14worktree_strip18WorktreeMenuHandleEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1E_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EB1K_(a1 + 0x1510,a1 + 0x1530);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
        if v47 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1004647ec */ panic!("kuna: unstructured goto to label_1004647ec");
        }
// label_100463834:
        *(v47[1] as *mut u64) = 0;
        *(&mut v47[1][8] as *mut u64) = 0;
        v76._8_8_ = 1;
        v76._0_8_ = 1;
        *v47 = v76._0_16_;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
        v73 = v1;
        if v48 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10046477c */ panic!("kuna: unstructured goto to label_10046477c");
        }
        *v48 = 1;
        v48[1] = 1;
        *(&mut v48[2] as *mut u8) = 0;
        v65 = *((a1 + 0x1510) as *mut *mut i64);
        v57 = *((a1 + 0x1518) as *mut u64);
        v64 = v57 & v63;
        v46 = *((v65 as i64 + v64) as *mut i64);
        v56 = CONCAT17(-(v46 < 0),CONCAT16(-((((v46 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v46 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v46 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v46 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v46 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v46 as u64) >> 8) as u8) < b'\0'),-((v46 as u8) < b'\0'))))))));
        v50 = v47;
        if v56 != 0 {
          /* kuna: unstructured goto to label_10046388c */ panic!("kuna: unstructured goto to label_10046388c");
        }
      }
      v46 = 8;
      loop {
        v64 = v64 + v46 & v57;
        v60 = *((v65 as i64 + v64) as *mut i64);
        v56 = CONCAT17(-(v60 < 0),CONCAT16(-((((v60 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v60 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v60 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v60 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v60 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v60 as u64) >> 8) as u8) < b'\0'),-((v60 as u8) < b'\0'))))))));
        v46 += 8;
        if !(v56 == 0) {
          break;
        }
      }
// label_10046388c:
      v56 = (v56 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v56 & 0x5555555555555555) << 1;
      v56 = (v56 & 0xcccccccccccccccc) >> 2 | (v56 & 0x3333333333333333) << 2;
      v56 = (v56 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v56 & 0xf0f0f0f0f0f0f0f) << 4;
      v56 = (v56 & 0xff00ff00ff00ff00) >> 8 | (v56 & 0xff00ff00ff00ff) << 8;
      v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
      v56 = v64 + ((LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3) & v57;
      v64 = *((v65 as i64 + v56) as *mut u8) as u64;
      if b'\0' <= *((v65 as i64 + v56) as *mut u8) {
        v46 = *v65;
        v64 = CONCAT17(-(v46 < 0),CONCAT16(-((((v46 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v46 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v46 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v46 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v46 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v46 as u64) >> 8) as u8) < b'\0'),-((v46 as u8) < b'\0'))))))));
        v64 = (v64 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v64 & 0x5555555555555555) << 1;
        v64 = (v64 & 0xcccccccccccccccc) >> 2 | (v64 & 0x3333333333333333) << 2;
        v64 = (v64 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v64 & 0xf0f0f0f0f0f0f0f) << 4;
        v64 = (v64 & 0xff00ff00ff00ff00) >> 8 | (v64 & 0xff00ff00ff00ff) << 8;
        v64 = (v64 & 0xffff0000ffff0000) >> 0x10 | (v64 & 0xffff0000ffff) << 0x10;
        v56 = (LZCOUNT(v64 >> 0x20 | v64 << 0x20) as u64) >> 3;
        v64 = *((v65 as i64 + v56) as *mut u8) as u64;
      }
      *((v65 as i64 + v56) as *mut u8) = v5 >> 1;
      *((v65 as i64 + (v56 - 8 & v57) + 8) as *mut u8) = v5 >> 1;
      v65 = &mut v65[v56 * -4];
      v65[-4] = v71 as i64;
      v65[-3] = v1 as i64;
      v65[-2] = v50 as i64;
      v65[-1] = v48 as i64;
      v77._0_8_ = *((a1 + 0x1520) as *mut i64) - (v64 & 1);
      v77._8_8_ = *((a1 + 0x1528) as *mut i64) + 1;
      *((a1 + 0x1520) as *mut [u8; 16]) = v77._0_16_;
      /* kuna: unstructured goto to label_1004638dc */ panic!("kuna: unstructured goto to label_1004638dc");
    }
// label_1004637b4:
    v4 = (v57 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v57 >> 7 & 0xff00ff00ff00ff) << 8;
    v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
    v65 = (v60 + (v64 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v56) * -0x20) as *mut i64;
    if v65[-3] as *mut u64 == v1 && v65[-4] as *mut u8 == v71 {
      /* kuna: unstructured goto to label_1004638dc */ panic!("kuna: unstructured goto to label_1004638dc");
    }
    v57 = v57 - 1 & v57;
  }
// label_1004637f4:
  v46 += 8;
  v64 = v64 + v46 & v56;
  v79._0_8_ = *((v60 + v64) as *mut u64);
  v79._8_8_ = 0;
  v57 = CONCAT17(-((v79._0_8_ >> 0x38) as u8 == v67),CONCAT16(-((v79._0_8_ >> 0x30) as u8 == v67),CONCAT15(-((v79._0_8_ >> 0x28) as u8 == v67),CONCAT14(-((v79._0_8_ >> 0x20) as u8 == v67),CONCAT13(-((v79._0_8_ >> 0x18) as u8 == v67),CONCAT12(-((v79._0_8_ >> 0x10) as u8 == v67),CONCAT11(-((v79._0_8_ >> 8) as u8 == v67),-(v79._0_8_ as u8 == v67)))))))) & 0x8080808080808080;
  if v57 != 0 {
    /* kuna: unstructured goto to label_1004637b4 */ panic!("kuna: unstructured goto to label_1004637b4");
  }
  /* kuna: unstructured goto to label_1004637e4 */ panic!("kuna: unstructured goto to label_1004637e4");
// label_1004638dc:
  v85 = v65[-2] as *mut u64;
  v68 = v65[-1] as *mut u64;
  v57 = *v85;
  *v85 = v57 + 1;
  if (0xffffffffffffffff <= v57 || (v57 = *v68, *v68 = v57 + 1, 0xffffffffffffffff <= v57)) {
    (*(SoftwareBreakpoint(1,0x100464764) as *mut *const ()))();
    return;
  }
  v110 = v85;
  v44 = v68;
  v79._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v75[5],*((a1 + 0x1488) as *mut u32),*((a1 + 0x148c) as *mut u32));
  v46 = SUB168(v79._0_16_,0);
  if (v46 == 0 || ((**((SUB168(v79._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v22), CONCAT71(v182,v181) != 0x2f5ef3221bcf1518 || CONCAT71(v180,v22) != 0x71717512d01fabd2)) {
// label_100464850:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_delta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x3e,0x109507858);
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_thread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x17,0x109507858);
  }
  v22 = v2;
  v180 = v17;
  v181 = v59;
  v182 = v18;
  if *((v46 + 0x1550) as *mut i64) != 0 {
    v60 = 0;
    v56 = *((v46 + 0x1540) as *mut u64);
    v61 = *((v46 + 0x1538) as *mut i64);
    v64 = v63 & v56;
    v80._0_8_ = *((v61 + v64) as *mut u64);
    v80._8_8_ = 0;
    v57 = CONCAT17(-((v80._0_8_ >> 0x38) as u8 == v67),CONCAT16(-((v80._0_8_ >> 0x30) as u8 == v67),CONCAT15(-((v80._0_8_ >> 0x28) as u8 == v67),CONCAT14(-((v80._0_8_ >> 0x20) as u8 == v67),CONCAT13(-((v80._0_8_ >> 0x18) as u8 == v67),CONCAT12(-((v80._0_8_ >> 0x10) as u8 == v67),CONCAT11(-((v80._0_8_ >> 8) as u8 == v67),-(v80._0_8_ as u8 == v67)))))))) & 0x8080808080808080;
// label_100463998:
    if v57 != 0 {
      v4 = (v57 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v57 >> 7 & 0xff00ff00ff00ff) << 8;
      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
      v66 = v61 + (v64 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v56) * -0x10;
      if v1 == *((v66 + -8) as *mut *mut u64) && v71 == *((v66 + -0x10) as *mut *mut u8) {
        __RNvMs3_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view15worktree_mountsNtB5_14WorktreeMounts31worktree_mount_status_for_label(v46,&mut v22);
        v87 = 2;
        v86 = 1;
        /* kuna: unstructured goto to label_100463aa8 */ panic!("kuna: unstructured goto to label_100463aa8");
      }
      v57 = v57 - 1 & v57;
      /* kuna: unstructured goto to label_100463998 */ panic!("kuna: unstructured goto to label_100463998");
    }
    if NEON_umaxv(CONCAT17(-(SUB161(v80._0_16_,7) == 0xff),CONCAT16(-(SUB161(v80._0_16_,6) == 0xff),CONCAT15(-(SUB161(v80._0_16_,5) == 0xff),CONCAT14(-(SUB161(v80._0_16_,4) == 0xff),CONCAT13(-(SUB161(v80._0_16_,3) == 0xff),CONCAT12(-(SUB161(v80._0_16_,2) == 0xff),CONCAT11(-(SUB161(v80._0_16_,1) == 0xff),-(SUB161(v80._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
      v60 += 8;
      v64 = v64 + v60 & v56;
      v80._0_8_ = *((v61 + v64) as *mut u64);
      v80._8_8_ = 0;
      v57 = CONCAT17(-((v80._0_8_ >> 0x38) as u8 == v67),CONCAT16(-((v80._0_8_ >> 0x30) as u8 == v67),CONCAT15(-((v80._0_8_ >> 0x28) as u8 == v67),CONCAT14(-((v80._0_8_ >> 0x20) as u8 == v67),CONCAT13(-((v80._0_8_ >> 0x18) as u8 == v67),CONCAT12(-((v80._0_8_ >> 0x10) as u8 == v67),CONCAT11(-((v80._0_8_ >> 8) as u8 == v67),-(v80._0_8_ as u8 == v67)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_100463998 */ panic!("kuna: unstructured goto to label_100463998");
    }
  }
  v57 = __RNvMs3_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view15worktree_mountsNtB5_14WorktreeMounts31worktree_mount_status_for_label(v46,&mut v22);
  v22 = v2;
  v180 = v17;
  v181 = v59;
  v182 = v18;
  if __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread20is_creating_worktree(a1,&mut v22) & 1 != 0 { // branch-flip
    v86 = 0;
    v87 = 0;
// label_100463aa8:
    v52 = 0xc;
    v49 = 0x10774ccd9;
// label_100463ab4:
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,v49,v52);
    v223 = v182;
    v27._1_7_ = (CONCAT17(v181,v180) >> 8) as [u8; 7];
    v27._0_1_ = v180 as u8;
    v226 = ((v184 as [u8; 7]) >> 8) as [u8; 6];
    v225 = v184 as u8;
    v224 = v183;
    if v22 == 0xff {
      v2 = a2[1][8];
      /* kuna: unstructured goto to label_1004646f8 */ panic!("kuna: unstructured goto to label_1004646f8");
    }
    v209 = v182;
    v211 = (CONCAT62(v226,CONCAT11(v225,v183)) >> 8) as [u8; 7];
    v210 = v183;
    v36 = CONCAT17(v181,v180);
// label_100463b80:
    v12._8_7_ = v209;
    v12._0_8_ = v36;
    v28 = v22;
    v111 = v210;
    v112 = v211;
  }
  else {
    if v57 & 0xff == 0 {
      v86 = 0;
      v87 = 1;
      /* kuna: unstructured goto to label_100463aa8 */ panic!("kuna: unstructured goto to label_100463aa8");
    }
    if v57 as u32 & 0xff == 2 {
      v86 = 0;
      v87 = 4;
      v52 = 0xb;
      v49 = 0x10774ccce;
      /* kuna: unstructured goto to label_100463ab4 */ panic!("kuna: unstructured goto to label_100463ab4");
    }
    v86 = 0;
    v2 = a2[1][8];
    if v2 == 0xff {
      v87 = 3;
      v49 = 0x10774ccd9;
      v52 = 0xc;
      /* kuna: unstructured goto to label_100463ab4 */ panic!("kuna: unstructured goto to label_100463ab4");
    }
    v87 = 0xff;
// label_1004646f8:
    if v2 != 0xff {
      if v2 != 0x19 { // branch-flip
        v49 = *(&mut a2[1][8] as *mut u64);
        v180 = ((v49 as u64) >> 8) as [u8; 7];
        v22 = v49 as u8;
        v182 = ((*(a2[2] as *mut u64) as u64) >> 8) as [u8; 7];
        v181 = *(a2[2] as *mut u64) as u8;
        v184 = ((*(&mut a2[2][8] as *mut u64) as u64) >> 8) as [u8; 7];
        v183 = *(&mut a2[2][8] as *mut u64) as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v22,&mut a2[1][8]);
      }
      v36 = CONCAT17(v181,v180);
      v209 = v182;
      v211 = v184;
      v210 = v183;
      if v22 != 0xff {
        /* kuna: unstructured goto to label_100463b80 */ panic!("kuna: unstructured goto to label_100463b80");
      }
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,0x10774ccce,0xb);
    v7._1_7_ = v180;
    v7[0] = v22;
    v7[8] = v181;
    v7._9_7_ = v182;
    v12._0_15_ = SUB1615(v7._0_16_,1);
    v28 = v22;
    v111 = v183;
    v112 = v184;
  }
  v47 = &mut a2[1][8] as *mut [u8; 16];
  v180 = ((a2 as u64) >> 8) as [u8; 7];
  if v26 != 0xff { // branch-flip
    v27._1_7_ = ((&mut v26 as u64) >> 8) as [u8; 7];
    v27._0_1_ = SUB81(&mut v26,0);
    v184 = ((&mut v27 as u64) >> 8) as [u8; 7];
    v183 = &mut v27 as u8;
    v185 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    v186 = &mut v28;
    v187 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v49 = 0x1093509b0;
  }
  else {
    v184 = ((&mut v28 as u64) >> 8) as [u8; 7];
    v183 = &mut v28 as u8;
    v185 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v49 = 0x1093509bc;
  }
  v182 = 0x106a007;
  v181 = 0x94;
  v22 = a2 as u8;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v29,v49,&mut v22);
  v69 = (v3 as u64) as *mut u64;
  v55 = 7;
  v53 = v55;
  if v3 == 0 {
    v53 = 0xe;
  }
  if v3 == 0 {
    v55 = 0;
  }
  v73 = (v55 as u64) as *mut u64;
  if v23[0] == -2 {
    __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v30,0x8a);
    /* kuna: unstructured goto to label_100463cec */ panic!("kuna: unstructured goto to label_100463cec");
  }
  if (v96 != -1 && (0 <= v99)) {
    if __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v97,v98,v100,v101) & 1 != 0 { // branch-flip
// label_100463ca0:
      v49 = 0x20;
    }
    else {
      v49 = 0x1f;
    }
  }
  else {
    if v96 != -1 {
      /* kuna: unstructured goto to label_100463ca0 */ panic!("kuna: unstructured goto to label_100463ca0");
    }
    v49 = 0x1e;
  }
  __RNvXs_CshKE9c8cdGjb_11delta_iconsNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconINtNtCs8Mbv00yxnRz_4core7convert4FromNtB4_13DeltaIconNameE4from(v30,v49);
// label_100463cec:
  v116 = 0x3f600000;
  v115 = v53;
  __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v31,v30,0x109516f48);
  v84 = v23[0];
  v51 = (v53 as u64) as *mut u8;
  v82 = v1;
  v83 = v71;
  if (*a2)[0] == 0x19 {
    /* kuna: unstructured goto to label_100464788 */ panic!("kuna: unstructured goto to label_100464788");
  }
  v45._0_16_ = *a2;
  v208 = *(a2[1] as *mut u64);
  v2 = (*v47)[0];
  v71 = (v53 as u64) as *mut u8;
  v1 = v69;
  loop {
    v69 = v75;
    v59 = 0xff;
    if v2 != 0xff {
      if v2 != 0x19 { // branch-flip
        v184 = ((*(v47[1] as *mut u64) as u64) >> 8) as [u8; 7];
        v183 = *(v47[1] as *mut u64) as u8;
        v180 = ((*(*v47 as *mut u64) as u64) >> 8) as [u8; 7];
        v22 = *(*v47 as *mut u64) as u8;
        v182 = ((*(&mut (*v47)[8] as *mut u64) as u64) >> 8) as [u8; 7];
        v181 = *(&mut (*v47)[8] as *mut u64) as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v22,v47);
      }
      v59 = *(&mut v74[0xe] as *mut u8);
      v118 = SUB167(*((v74 as i64 + 0x71) as *mut [u8; 16]),8);
      v117 = SUB168(*((v74 as i64 + 0x71) as *mut [u8; 16]),0);
      v120 = v184;
      v119 = v183;
    }
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v32,0x109536c60);
    v49 = v113;
    v128 = 5;
    v130 = 0x18;
    v131 = 0x10774cce5;
    v132 = 0xf;
    v147 = 5;
    v144 = 0;
    v145 = 0;
    v125 = 0xffffffff;
    v126 = 0xffffffff;
    v151 = 0xff;
    v121 = 0;
    v146 = 0x1010101;
    v8[0] = 0xff;
    v134 = 0xff;
    v135 = 0xff;
    v136 = 0xff;
    v153 = 0xff;
    v150 = dat_107397bd0 as u32;
    v137 = 0;
    v138 = 0;
    v152 = 5;
    v139 = 0;
    v140 = 0;
    v122 = 0;
    v123 = 8;
    v124 = 0;
    v42._0_16_ = ZEXT816(0);
    v143 = 0;
    v127 = 2;
    v148 = 1;
    v149 = v86 | v1 as u8;
    v129 = v63;
    v141._0_16_ = v42._0_16_;
    v142._0_16_ = v42._0_16_;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,v113,v114);
    if v29 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v29,1);
    }
    v8._1_7_ = v180;
    v8[0] = v22;
    v8[8] = v181;
    v8._9_7_ = v182;
    v133 = CONCAT71(v184,v183);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v33,0x109516f60);
    *((v154 + 0x1b8) as *mut u64) = 0x3e00000000000001;
    *((v154 + 0x1c0) as *mut u64) = 0x3e00000000000001;
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v34,v31);
    v79._0_16_ = *a2;
    v182 = SUB167(v79._0_16_,9);
    v181 = SUB161(v79._0_16_,8);
    v180 = SUB167(v79._0_16_,1);
    v22 = SUB161(v79._0_16_,0);
    v184 = ((*(a2[1] as *mut u64) as u64) >> 8) as [u8; 7];
    v183 = *(a2[1] as *mut u64) as u8;
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v35);
    v9._1_7_ = v180;
    v9[0] = v22;
    v9[8] = v181;
    v9._9_7_ = v182;
    v158 = CONCAT71(v184,v183);
    v159 = 0;
    v156 = 2;
    *((v155 + 0x230) as *mut u64) = 0x3e00000000000001;
    *((v155 + 0x220) as *mut u64) = 0x3e00000000000001;
    v157 = v73 as i32;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v22,v35,0x1095112a8);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v34,&mut v22);
    v2 = v26;
    v70 = SUB84(v71,0);
    if v26 != 0xff {
      v213 = CONCAT17(v106,v105);
      v214 = v107;
      v216 = v109;
      v215 = v108;
      memcpy(&mut v36,v33,0x530);
      v212 = v2;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,0x10774c0f2,1);
      __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v27);
      v10._1_7_ = v180;
      v10[0] = v22;
      v10[8] = v181;
      v10._9_7_ = v182;
      v243 = CONCAT71(v184,v183);
      v244 = 0;
      v241 = 2;
      v240 = 0x3e4ccccd00000001;
      v242 = v70;
      __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v22,&mut v27,0x1095112a8);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v37,&mut v22);
      memcpy(v38,&mut v36,0x530);
      __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v22);
      v13._1_8_ = v213;
      v13[0] = v212;
      v13._9_7_ = v214;
      v190 = CONCAT71(v216,v215);
      v191 = 0;
      v188 = 2;
      v189 = v70;
      __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v6,&mut v22,0x1095112a8);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v39,v6);
      memcpy(v33,v38,0x530);
    }
    v74 = &mut v24;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,0x10774c0f2,1);
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v40);
    v11._1_7_ = v180;
    v11[0] = v22;
    v11[8] = v181;
    v11._9_7_ = v182;
    v163 = CONCAT71(v184,v183);
    v164 = 0;
    v161 = 2;
    v160 = 0x3e4ccccd00000001;
    v162 = v70;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v22,v40,0x1095112a8);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v34,&mut v22);
    v6._1_15_ = v12._0_15_;
    v6[0] = v28;
    v222 = CONCAT71(v112,v111);
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v27);
    v10._0_16_ = v6._0_16_;
    v243 = v222;
    v244 = 0;
    v241 = 2;
    a2 = (v87 as u64) as *mut [u8; 16];
    v75 = &mut v27;
    if (v87 != 0xff && (v87 != 4)) {
      v71 = v38;
      v242 = v70;
      __RNvMNtNtCsknDSj2gI8Pz_4gpui8elements9animationNtB2_9Animation3new(v38,2,0);
      v220 = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
      v73 = &mut v25;
      if v50 != core::ptr::null_mut__ {
        v78._8_8_ = 1;
        v78._0_8_ = 1;
        *v50 = v78._0_16_;
        *(v50[1] as *mut u64) = 0x3ecccccd3ecccccd;
        v46 = *(*v41 as *mut i64) + -1;
        *(*v41 as *mut i64) = v46;
        if v46 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(&mut v41);
        }
        v41 = v50;
        v219 = 0x1095611c0;
        v200 = v217;
        v201 = v218;
        v204 = CONCAT71(v221,v220);
        v202 = v50;
        v203 = 0x1095611c0;
        v199 = 0x4170000000000001;
        v192 = 5;
        v194 = 0x18;
        v195 = 0x10774c0f3;
        v196 = 0xf;
        v193 = v63;
        memcpy(&mut v22,&mut v27,0x5c0);
        v205 = 1;
        v197 = 1;
        v198 = 0x109537f18;
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements9animation16AnimationElementNtNtNtNtCsEUXNfmgVVH_2ui10components5label5label5LabelEECs8hsSsqM5tuH_9delta_app(&mut v36,&mut v22);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v34,&mut v36);
        memcpy(&mut v36,v33,0x530);
        /* kuna: unstructured goto to label_100464380 */ panic!("kuna: unstructured goto to label_100464380");
      }
    }
    else {
      v242 = v70;
      __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v22,&mut v27,0x1095112a8);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v34,&mut v22);
      memcpy(&mut v36,v33,0x530);
// label_100464380:
      a2 = (v87 as u64) as *mut [u8; 16];
      v73 = &mut v25;
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(&mut v22,&mut v36);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8hsSsqM5tuH_9delta_app(v42,&mut v22);
      v79._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v69[5],*((a1 + 0x1468) as *mut u32),*((a1 + 0x146c) as *mut u32));
      if (SUB168(v79._0_16_,0) == 0 || ((**((SUB168(v79._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v22), CONCAT71(v182,v181) != -0x2344e38188eb87cd || CONCAT71(v180,v22) != 0x478b2f588ca61d1f)) {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_thread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x17,0x109507858);
      }
      a1 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView23effective_thread_runner(SUB168(v79._0_16_,0),v69);
      v57 = *v68;
      *v68 = v57 + 1;
      if 0xffffffffffffffff <= v57 {
        (*(SoftwareBreakpoint(1,0x100464764) as *mut *const ()))();
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x718,8) as *mut u8;
      if v51 != core::ptr::null_mut__ { // branch-flip
        memcpy(v51,v32,0x6e8);
        v51[0x6e8] = v15;
        *(&mut v51[0x6e9] as *mut u64) = v24;
        *(&mut v51[0x6f1] as *mut u64) = CONCAT17(v103,v102);
        *(&mut v51[0x6f8] as *mut u64) = CONCAT71(v104,v103);
        v51[0x700] = v87 as u8;
        v51[0x701] = a3;
        *(&mut v51[0x708] as *mut u64) = 0;
        v27._0_1_ = 5;
        v225 = 0x18;
        v223 = v63 as [u8; 7];
        v228 = 0x10774ccf4;
        v229 = 0xd;
        v230 = v51;
        v231 = 0x10953e150;
        v43 = core::ptr::null_mut__;
        v234 = 0;
        v236 = 0;
        v237 = 0;
        v238 = 0xff;
        v224 = v5;
        v233 = v85;
        memcpy(&mut v22,v21,0x1420);
        v206._0_16_ = v45._0_16_;
        v207 = v208;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14f0,8) as *mut i64;
        v71 = v51;
        if v65 != core::ptr::null_mut__ {
          *v65 = 1;
          v65[1] = 1;
          memcpy(&mut v65[2],&mut v22,0x1438);
          *(&mut v65[0x289] as *mut u8) = v59;
          *((v65 as i64 + 0x1449) as *mut u64) = v117;
          *((v65 as i64 + 0x1451) as *mut u64) = CONCAT17(v119,v118);
          v65[0x28b] = CONCAT71(v120,v119);
          v65[0x28c] = v81;
          v65[0x28d] = v72;
          v65[0x28e] = v91._0_8_;
          v65[0x28f] = v91._8_8_;
          v65[0x290] = v19;
          v65[0x291] = v88;
          v65[0x292] = v89;
          v65[0x293] = v90;
          v65[0x296] = v92;
          v65[0x297] = v93;
          *(&mut v65[0x294] as *mut [u8; 16]) = v20._0_16_;
          *(&mut v65[0x299] as *mut [u8; 16]) = v95._0_16_;
          v65[0x298] = v68 as i64;
          v65[0x29b] = v83 as i64;
          v65[0x29c] = v82 as i64;
          *(&mut v65[0x29d] as *mut u8) = a3;
          *((v65 as i64 + 0x14e9) as *mut u8) = a1 as u8 ^ 1;
          if (v43 != core::ptr::null_mut__ && (v72 = *v43, *v43 = v72 + -1, v72 + -1 == 0)) {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtCsd3o7nXBhynO_6thread6ThreadQL0_NtNtNtCsknDSj2gI8Pz_4gpui3app13async_context8AsyncAppEEp6OutputINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtBN_6result6ResultNtNtNtCscGBhQFTJiu4_15delta_telemetry6events15agent_messaging16AgentMessageWakeNtCs6SvTSpOxgPN_6anyhow5ErrorEEEL_E9drop_slowCs8hsSsqM5tuH_9delta_app(&mut v43);
          }
          v43 = v65;
          v232 = 0x10953e170;
          v179 = (CONCAT13(v239,CONCAT12(v238,v237)) >> 0x10) as u16;
          v177 = v237 as u8;
          v25 = CONCAT71(v27._1_7_,v27 as u8);
          v165 = CONCAT17(v224,v223);
          v166 = CONCAT17(v227,CONCAT61(v226,v225));
          v167 = v228;
          v168 = v229;
          v169 = v230;
          v170 = v231;
          v171 = v65;
          v14._8_8_ = v233 as u64;
          v14._0_8_ = 0x10953e170;
          v172 = v234;
          v173 = v235;
          v174 = 1;
          v176 = ((dat_107397c48 as u64) >> 0x20) as u32;
          v175 = dat_107397c48 as u32;
          v178 = 2;
          __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtCsEUXNfmgVVH_2ui10components12popover_menu11PopoverMenuNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view13worktree_menu12WorktreeMenuEEB20_(a0,&mut v25);
          v57 = *v68;
          *v68 = v57 - 1;
          if v57 - 1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell4CellNtNtCsknDSj2gI8Pz_4gpui8platform17TextRenderingModeEE9drop_slowB1f_(&mut v44);
          }
          if v84 != -2 { // branch-flip
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view15worktree_mounts23WorktreeMountLocationUiEBH_(v23);
            v3 = (*v47)[0];
            if v3 == 0xff {
              return;
            }
          }
          else {
            v3 = (*v47)[0];
            if v3 == 0xff {
              return;
            }
          }
          if v3 <= 0x18 {
            return;
          }
          v65 = *(&mut (*v47)[8] as *mut *mut i64);
          v72 = *v65;
          *v65 = v72 + -1;
          LORelease();
          if v72 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut (*v47)[8]);
            return;
          }
          return;
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x718);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x14f0);
    }
// label_10046477c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
    v51 = v71;
// label_100464788:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v45,a2);
    v2 = (*v47)[0];
    v71 = v51;
    v1 = v69;
  }
}