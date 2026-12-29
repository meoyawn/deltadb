// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::production_database_settings::open_selected_build
// Address: 0x100ad918c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app28production_database_settings19open_selected_build(mut a0: i32) -> u64 // return-dupe
{
  let mut v1: *mut *mut *mut u8; // x20 | x28
  let mut v2: i64; // x21
  let mut v3: *mut *mut u8; // stack - 0x78 | x22
  let mut v4: [u8; 16]; // q0 | stack - 0x240 | x1
  let mut v5: *mut u64; // stack - 0x148 | stack - 0x280 | x25 | x26
  let mut v6: *mut *mut *mut *mut u8; // stack - 0x158 | stack - 0x2c8 | x1 | x22
  let mut v7: *mut *mut *mut *mut u8; // stack - 0x158 | x27
  let mut v8: *mut *mut *mut u8; // tmp
  let mut v9: *mut *mut *mut u8; // tmp
  let mut v10: *mut *mut *mut *mut u8; // stack - 0x158 | stack - 0x2c8 | x1 | x22 | x27 | x8
  let mut v11: *mut u8; // stack - 0x168 | x8 | x9
  let mut v12: *mut *mut *mut u8; // stack - 0x90 | x1 | x8 | x9
  let mut v13: *mut *mut u8; // stack - 0x78 | x22 | x8
  let mut v14: u64; // d0 | stack - 0xf8
  let mut v15: *mut *mut *mut u8; // stack - 0x288 | x0 | x26
  let mut v16: *mut *mut *mut *mut u8; // d1 | stack - 0x158 | stack - 0x250 | x1
  let mut v17: u64; // stack - 0x258 | stack - 0x290 | w8 | x8
  let mut v18: [u8; 24]; // stack - 0x180
  let mut v19: *mut *mut *mut u8; // stack - 0x288 | stack - 0x2c0 | x26
  let mut v20: u64; // x0 | x23
  let mut v21: u64; // x19
  let mut v22: u64; // x19 | x8
  let mut v23: i64; // x20
  let mut v24: *mut *mut *mut u8; // x20 | x28
  let mut v25: *mut *const (); // stack - 0x70 | x24 | x8
  let mut v26: *mut *const (); // x26
  let mut v27: [u8; 16]; // x1:x0
  let mut v28: *mut u64; // stack - 0x280 | stack - 0x2b8 | x25
  let mut v29: [u8; 16]; // q0 | stack - 0x278 | stack - 0x2b0 | x1
  let mut v30: [u8; 16]; // q1 | stack - 0x268 | stack - 0x2a0 | x0 | x1
  let mut v31: *mut u64; // stack - 0x148 | stack - 0x280 | x1 | x25 | x26
  let mut v32: [u8; 16]; // q0 | stack - 0x278
  let mut v33: [u8; 16]; // q1 | stack - 0x268
  let mut v34: u64; // stack - 0x258 | x8
  let mut v35: *mut *mut *mut u8; // q1 | stack - 0x248 | x24
  let mut v36: *mut *mut *mut *mut u8; // d0 | stack - 0x138 | stack - 0x230
  let mut v37: *mut *const (); // q0 | stack - 0x130 | stack - 0x228
  let mut v38: u64; // d1 | stack - 0x128 | stack - 0x220
  let mut v39: u64; // q1 | stack - 0x120 | stack - 0x218
  let mut v40: u64; // d1 | stack - 0x118 | stack - 0x210
  let mut v41: u64; // q1 | stack - 0x110 | stack - 0x208
  let mut v42: u64; // d0 | stack - 0x108 | stack - 0x200
  let mut v43: u64; // q0 | stack - 0x100 | stack - 0x1f8
  let mut v44: u64; // d0 | stack - 0x1f0 | stack - 0xf8
  let mut v45: u64; // q0 | stack - 0x1e8 | stack - 0xf0
  let mut v46: u64; // d1 | stack - 0x1e0 | stack - 0xe8
  let mut v47: u64; // q1 | stack - 0x1d8 | stack - 0xe0
  let mut v48: u64; // d1 | stack - 0x1d0 | stack - 0xd8
  let mut v49: u64; // q1 | stack - 0x1c8 | stack - 0xd0
  let mut v50: u64; // d0 | stack - 0x1c0 | stack - 0xc8
  let mut v51: u64; // q0 | stack - 0x1b8 | stack - 0xc0
  let mut v52: u64; // d0 | stack - 0x1b0 | stack - 0xb8
  let mut v53: u64; // q0 | stack - 0x1a8 | stack - 0xb0
  let mut v54: u64; // d1 | stack - 0x1a0 | stack - 0xa8
  let mut v55: u64; // q1 | stack - 0x198 | stack - 0xa0
  let mut v56: u64; // stack - 0x190 | stack - 0x98 | x8
  let mut v57: u64; // stack - 0x160 | x9
  let mut v58: *mut *mut *mut u8; // stack - 0x150 | stack - 0x288 | stack - 0x2d0 | x20 | x21 | x25
  let mut v59: *mut u64; // stack - 0x148 | x19 | x26 | x8
  let mut v60: *mut *const (); // stack - 0x140
  let mut v61: *mut *mut *mut *mut u8; // d0 | stack - 0x138 | x8
  let mut v62: *mut *const (); // q0 | stack - 0x130
  let mut v63: u64; // d1 | stack - 0x128
  let mut v64: u64; // q1 | stack - 0x120
  let mut v65: u64; // d1 | stack - 0x118
  let mut v66: u64; // q1 | stack - 0x110
  let mut v67: u64; // d0 | stack - 0x108
  let mut v68: u64; // q0 | stack - 0x100
  let mut v69: u64; // q0 | stack - 0xf0
  let mut v70: u64; // d1 | stack - 0xe8
  let mut v71: u64; // q1 | stack - 0xe0
  let mut v72: u64; // d1 | stack - 0xd8
  let mut v73: u64; // q1 | stack - 0xd0
  let mut v74: u64; // d0 | stack - 0xc8
  let mut v75: u64; // q0 | stack - 0xc0
  let mut v76: u64; // d0 | stack - 0xb8
  let mut v77: u64; // q0 | stack - 0xb0
  let mut v78: u64; // d1 | stack - 0xa8
  let mut v79: u64; // q1 | stack - 0xa0
  let mut v80: u64; // stack - 0x98 | x8
  let mut v81: *mut *const (); // stack - 0x88 | x25 | x9
  let mut v82: u64; // stack - 0x80 | x2
  let mut v83: *mut *const (); // stack - 0x70 | x24
  
  __RNvNtCs82bWklYMk3w_3std3env11current_exe(&mut v10);
  v8 = v58 as *mut *mut *mut u8;
  v6 = v10;
  if v10 != 0xffffffffffffffff as *mut *mut *mut *mut u8 { // branch-flip
    v5 = v59;
    __RNvNtCslNj21SK8CUd_21delta_release_channel12installation22cli_candidates_for_app(&mut v10,v58,v59);
    v9 = v58 as *mut *mut *mut u8;
    v7 = v10;
    v21 = v59 as i64 * 0x18;
    v1 = (v58 as i64 + v59 as i64 * 3 * 8) as *mut *mut *mut u8;
    v24 = v58 as *mut *mut *mut u8;
    if v59 != core::ptr::null_mut__ {
      v23 = 0;
      loop {
        v25 = (v9 as i64 + v23) as *mut *const ();
        v2 = *(v25 as *mut i64);
        v3 = *(&mut v25[8] as *mut *mut *mut u8);
        v25 = *(&mut v25[0x10] as *mut *mut *const ());
        if __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path7is_file(v3,v25) & 1 != 0 {
          if v2 == -1 {
            /* kuna: unstructured goto to label_100ad9208 */ panic!("kuna: unstructured goto to label_100ad9208");
          }
          if v21 + -0x18 != v23 {
            v26 = (v9 as i64 + v23 + 0x20) as *mut *const ();
            v22 = ((v21 - v23) - 0x18) as u64 / 0x18;
            loop {
              if *(&mut v26[-8] as *mut i64) != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v26 as *mut u64),*(&mut v26[-8] as *mut i64),1);
              }
              v26 = &mut v26[0x18];
              v22 -= 1;
              if !(v22 != 0) {
                break;
              }
            }
          }
          if v7 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v7 as i64 * 0x18,8);
          }
          v11 = 0x107805102 as *mut u8;
          if a0 == 0 {
            v11 = _devui::components::popover_menu::PopoverMenuElementState_ui::components::context_menu::ContextMenu_ui::components::popover_menu::PopoverMenuElementState_delta_app::mcp_settings::McpProviderPicker_ui::components::popover_menu::PopoverMenuElementState_delta_app::native_thread_view::worktree_menu::WorktreeMenu_ui::components::popover_menu::PopoverMenuElementState_delta_app::native_thread_view::worktree_picker::WorktreePicker_arena_callback_runs_once_;
          }
          v57 = 6;
          if a0 == 0 {
            v57 = 3;
          }
          __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(&mut v10,v3,v25);
          v13 = &mut v11;
          v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x109361dee,&mut v13);
          __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v10,v81,v82);
          if v12 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v12,1);
          }
          __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v10,_open__,4);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x107805108,0x12);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x10780511a,0xf);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x107805129,0xf);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x107805138,0x17);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x1078019e0,0x10);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x10780514f,0x15);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,_JOINleftopen__,4);
          v27 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(v3,v25);
          if (SUB168(v27,0) != 0 && (SUB168(v27,8) != 0)) {
            __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3cwd(&mut v10,SUB168(v27,0),SUB168(v27,8));
          }
          if a0 != 0 {
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x1078019f0,0x10);
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x107805164,9);
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x10780516d,10);
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x107805177,0x11);
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x107805188,0x16);
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v14,0x10780519e,9);
          }
          v52 = v76;
          v53 = v77;
          v54 = v78;
          v55 = v79;
          v56 = v80;
          v44 = v14;
          v45 = v69;
          v46 = v70;
          v47 = v71;
          v48 = v72;
          v49 = v73;
          v50 = v74;
          v51 = v75;
          v36 = v61;
          v37 = v62;
          v38 = v63;
          v39 = v64;
          v40 = v65;
          v41 = v66;
          v42 = v67;
          v43 = v68;
          v4._8_8_ = v60 as u64;
          v4._0_8_ = v59 as u64;
          v16 = v10;
          v35 = v58 as *mut *mut *mut u8;
          __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command6output(&mut v15,&mut v16);
          v5 = v31;
          if v15 != 0xffffffffffffffff as *mut *mut *mut u8 { // branch-flip
            v29._0_16_ = v32._0_16_;
            v30._0_16_ = v33._0_16_;
            v17 = v34;
            v19 = v15;
            v28 = v31;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs8hsSsqM5tuH_9delta_app(&mut v16);
            if v17 as i32 == 0 {
              if v15 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v15,1);
              }
              if v29._8_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30._0_8_,v29._8_8_,1);
              }
              if v2 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
              }
              if v6 == core::ptr::null_mut__ {
                return 0;
              }
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v6,1);
              return 0;
            }
            __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v16,v30._0_8_,v30._8_8_);
            v12 = 0x1078051d8 as *mut *mut *mut u8;
            if a0 == 0 {
              v12 = 0x1078051cd as *mut *mut *mut u8;
            }
            v81 = 0xa as *mut *const ();
            if a0 == 0 {
              v81 = 0xb as *mut *const ();
            }
            v27 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(v35,v4._0_8_);
            v31 = SUB168(v27,8);
            v15 = SUB168(v27,0);
            v10 = &mut v12;
            v58 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
            v60 = __RNvXsI_NtCs82bWklYMk3w_3std7processNtB5_10ExitStatusNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            v61 = &mut v15;
            v62 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
            v59 = &mut v17;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v18,0x109361df3,&mut v10);
            v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v18);
            if 1 <= (v16 as i64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v16,1);
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process6OutputECs8hsSsqM5tuH_9delta_app(&mut v19);
          }
          else {
            v12 = &mut v13;
            v81 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            v13 = v3;
            v83 = v25;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v10,0x10935790f,&mut v12);
            v20 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v5,&mut v10);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs8hsSsqM5tuH_9delta_app(&mut v16);
          }
          if v2 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
          }
          if v6 == core::ptr::null_mut__ {
            return v20;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v6,1); // return-dupe
          return v20;
        }
        if v2 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
        }
// label_100ad9208:
        v23 += 0x18;
        if !(v21 - v23 != 0) {
          break;
        }
      }
      v24 = v1;
    }
    v31 = v5;
    v10 = &mut v15;
    v58 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v15 = v8;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v16,0x109364db2,&mut v10);
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v10);
    v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v10);
    v22 = v1 as i64 - v24 as i64;
    if v22 != 0 {
      v22 /= 0x18;
      v24 = &mut v24[1];
      loop {
        if v24[-1] != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v24,v24[-1],1);
        }
        v24 = &mut v24[3];
        v22 -= 1;
        if !(v22 != 0) {
          break;
        }
      }
    }
    if v7 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v7 as i64 * 0x18,8);
    }
    if v6 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v6,1);
    }
  }
  else {
    v20 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs8hsSsqM5tuH_9delta_app(v58,0x1078051a7,0x26);
  }
  return v20;
}
