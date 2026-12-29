// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::production_database_settings::open_selected_build
// Address: 0x100ad918c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCs8hsSsqM5tuH_9delta_app28production_database_settings19open_selected_build(int a0) // return-dupe
{
  char ***v1; // x20 | x28
  long v2; // x21
  char **v3; // stack - 0x78 | x22
  char v4 [16]; // q0 | stack - 0x240 | x1
  unsigned long *v5; // stack - 0x148 | stack - 0x280 | x25 | x26
  char ****v6; // stack - 0x158 | stack - 0x2c8 | x1 | x22
  char ****v7; // stack - 0x158 | x27
  char ***v8; // tmp
  char ***v9; // tmp
  char ****v10; // stack - 0x158 | stack - 0x2c8 | x1 | x22 | x27 | x8
  char *v11; // stack - 0x168 | x8 | x9
  char ***v12; // stack - 0x90 | x1 | x8 | x9
  char **v13; // stack - 0x78 | x22 | x8
  unsigned long v14; // d0 | stack - 0xf8
  char ***v15; // stack - 0x288 | x0 | x26
  char ****v16; // d1 | stack - 0x158 | stack - 0x250 | x1
  unsigned long v17; // stack - 0x258 | stack - 0x290 | w8 | x8
  char v18 [24]; // stack - 0x180
  char ***v19; // stack - 0x288 | stack - 0x2c0 | x26
  unsigned long v20; // x0 | x23
  unsigned long v21; // x19
  unsigned long v22; // x19 | x8
  long v23; // x20
  char ***v24; // x20 | x28
  void *v25; // stack - 0x70 | x24 | x8
  void *v26; // x26
  unsigned __int128 v27; // x1:x0
  unsigned long *v28; // stack - 0x280 | stack - 0x2b8 | x25
  char v29 [16]; // q0 | stack - 0x278 | stack - 0x2b0 | x1
  char v30 [16]; // q1 | stack - 0x268 | stack - 0x2a0 | x0 | x1
  unsigned long *v31; // stack - 0x148 | stack - 0x280 | x1 | x25 | x26
  char v32 [16]; // q0 | stack - 0x278
  char v33 [16]; // q1 | stack - 0x268
  unsigned long v34; // stack - 0x258 | x8
  char ***v35; // q1 | stack - 0x248 | x24
  char ****v36; // d0 | stack - 0x138 | stack - 0x230
  void *v37; // q0 | stack - 0x130 | stack - 0x228
  unsigned long v38; // d1 | stack - 0x128 | stack - 0x220
  unsigned long v39; // q1 | stack - 0x120 | stack - 0x218
  unsigned long v40; // d1 | stack - 0x118 | stack - 0x210
  unsigned long v41; // q1 | stack - 0x110 | stack - 0x208
  unsigned long v42; // d0 | stack - 0x108 | stack - 0x200
  unsigned long v43; // q0 | stack - 0x100 | stack - 0x1f8
  unsigned long v44; // d0 | stack - 0x1f0 | stack - 0xf8
  unsigned long v45; // q0 | stack - 0x1e8 | stack - 0xf0
  unsigned long v46; // d1 | stack - 0x1e0 | stack - 0xe8
  unsigned long v47; // q1 | stack - 0x1d8 | stack - 0xe0
  unsigned long v48; // d1 | stack - 0x1d0 | stack - 0xd8
  unsigned long v49; // q1 | stack - 0x1c8 | stack - 0xd0
  unsigned long v50; // d0 | stack - 0x1c0 | stack - 0xc8
  unsigned long v51; // q0 | stack - 0x1b8 | stack - 0xc0
  unsigned long v52; // d0 | stack - 0x1b0 | stack - 0xb8
  unsigned long v53; // q0 | stack - 0x1a8 | stack - 0xb0
  unsigned long v54; // d1 | stack - 0x1a0 | stack - 0xa8
  unsigned long v55; // q1 | stack - 0x198 | stack - 0xa0
  unsigned long v56; // stack - 0x190 | stack - 0x98 | x8
  unsigned long v57; // stack - 0x160 | x9
  char ***v58; // stack - 0x150 | stack - 0x288 | stack - 0x2d0 | x20 | x21 | x25
  unsigned long *v59; // stack - 0x148 | x19 | x26 | x8
  void *v60; // stack - 0x140
  char ****v61; // d0 | stack - 0x138 | x8
  void *v62; // q0 | stack - 0x130
  unsigned long v63; // d1 | stack - 0x128
  unsigned long v64; // q1 | stack - 0x120
  unsigned long v65; // d1 | stack - 0x118
  unsigned long v66; // q1 | stack - 0x110
  unsigned long v67; // d0 | stack - 0x108
  unsigned long v68; // q0 | stack - 0x100
  unsigned long v69; // q0 | stack - 0xf0
  unsigned long v70; // d1 | stack - 0xe8
  unsigned long v71; // q1 | stack - 0xe0
  unsigned long v72; // d1 | stack - 0xd8
  unsigned long v73; // q1 | stack - 0xd0
  unsigned long v74; // d0 | stack - 0xc8
  unsigned long v75; // q0 | stack - 0xc0
  unsigned long v76; // d0 | stack - 0xb8
  unsigned long v77; // q0 | stack - 0xb0
  unsigned long v78; // d1 | stack - 0xa8
  unsigned long v79; // q1 | stack - 0xa0
  unsigned long v80; // stack - 0x98 | x8
  void *v81; // stack - 0x88 | x25 | x9
  unsigned long v82; // stack - 0x80 | x2
  void *v83; // stack - 0x70 | x24
  
  __RNvNtCs82bWklYMk3w_3std3env11current_exe(&v10);
  v8 = (char ***)v58;
  v6 = v10;
  if (v10 != (char ****)0xffffffffffffffff) { // branch-flip
    v5 = v59;
    __RNvNtCslNj21SK8CUd_21delta_release_channel12installation22cli_candidates_for_app(&v10,v58,v59);
    v9 = (char ***)v58;
    v7 = v10;
    v21 = (long)v59 * 0x18;
    v1 = &((char ***)v58)[(long)v59 * 3];
    v24 = (char ***)v58;
    if (v59) {
      v23 = 0;
      do {
        v25 = (void *)((long)v9 + v23);
        v2 = *(long *)v25;
        v3 = *(char ***)&v25[8];
        v25 = *(void **)&v25[0x10];
        if (__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path7is_file(v3,v25) & 1) {
          if (v2 == -1) goto label_100ad9208;
          if (v21 + -0x18 != v23) {
            v26 = (void *)((long)v9 + v23 + 0x20);
            v22 = (unsigned long)((v21 - v23) - 0x18U) / 0x18;
            do {
              if (*(long *)&v26[-8])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v26,*(long *)&v26[-8],1);
              v26 = &v26[0x18];
              v22 -= 1;
            } while (v22);
          }
          if (v7)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,(long)v7 * 0x18,8);
          v11 = &dat_107805102;
          if (!a0)
            v11 = "devui::components::popover_menu::PopoverMenuElementState<ui::components::context_menu::ContextMenu>ui::components::popover_menu::PopoverMenuElementState<delta_app::mcp_settings::McpProviderPicker>ui::components::popover_menu::PopoverMenuElementState<delta_app::native_thread_view::worktree_menu::WorktreeMenu>ui::components::popover_menu::PopoverMenuElementState<delta_app::native_thread_view::worktree_picker::WorktreePicker>arena callback runs once";
          v57 = 6;
          if (!a0)
            v57 = 3;
          __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(&v10,v3,v25);
          v13 = &v11;
          v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v12,0x109361dee,&v13);
          __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&v10,v81,v82);
          if (v12)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v12,1);
          __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&v10,"open+",4);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x107805108,0x12);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x10780511a,0xf);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x107805129,0xf);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x107805138,0x17);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x1078019e0,0x10);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x10780514f,0x15);
          __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,"JOINleftopen+",4);
          v27 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(v3,v25);
          if ((SUB168(v27,0)) && (SUB168(v27,8)))
            __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3cwd(&v10,SUB168(v27,0),SUB168(v27,8));
          if (a0) {
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x1078019f0,0x10);
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x107805164,9);
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x10780516d,10);
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x107805177,0x11);
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x107805188,0x16);
            __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v14,0x10780519e,9);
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
          *(unsigned long *)&v4[8] = (unsigned long)v60;
          *(unsigned long *)v4 = (unsigned long)v59;
          v16 = v10;
          v35 = (char ***)v58;
          __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command6output(&v15,&v16);
          v5 = v31;
          if (v15 != (char ***)0xffffffffffffffff) { // branch-flip
            memcpy(&v29,&v32,0x10);
            memcpy(&v30,&v33,0x10);
            v17 = v34;
            v19 = v15;
            v28 = v31;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs8hsSsqM5tuH_9delta_app(&v16);
            if (!(int)v17) {
              if (v15)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v15,1);
              if (*(unsigned long *)&v29[8])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v30,*(unsigned long *)&v29[8],1);
              if (v2)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
              if (!v6)
                return 0;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v6,1);
              return 0;
            }
            __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&v16,*(unsigned long *)v30,*(unsigned long *)&v30[8]);
            v12 = &dat_1078051d8;
            if (!a0)
              v12 = &dat_1078051cd;
            v81 = (void *)0xa;
            if (!a0)
              v81 = (void *)0xb;
            v27 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(v35,*(unsigned long *)v4);
            v31 = SUB168(v27,8);
            v15 = SUB168(v27,0);
            v10 = &v12;
            v58 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
            v60 = __RNvXsI_NtCs82bWklYMk3w_3std7processNtB5_10ExitStatusNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            v61 = &v15;
            v62 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
            v59 = &v17;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v18,0x109361df3,&v10);
            v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v18);
            if (1 <= (long)v16)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v16,1);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process6OutputECs8hsSsqM5tuH_9delta_app(&v19);
          }
          else {
            v12 = &v13;
            v81 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            v13 = v3;
            v83 = v25;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v10,0x10935790f,&v12);
            v20 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v5,&v10);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs8hsSsqM5tuH_9delta_app(&v16);
          }
          if (v2)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
          if (!v6)
            return v20;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v6,1); // return-dupe
          return v20;
        }
        if (v2)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
label_100ad9208:
        v23 += 0x18;
      } while (v21 - v23);
      v24 = v1;
    }
    v31 = v5;
    v10 = &v15;
    v58 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v15 = v8;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v16,0x109364db2,&v10);
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v10);
    v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&v16,&v10);
    v22 = (long)v1 - (long)v24;
    if (v22) {
      v22 /= 0x18;
      v24 = &v24[1];
      do {
        if (v24[-1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v24,v24[-1],1);
        v24 = &v24[3];
        v22 -= 1;
      } while (v22);
    }
    if (v7)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,(long)v7 * 0x18,8);
    if (v6)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v6,1);
  }
  else {
    v20 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs8hsSsqM5tuH_9delta_app(v58,0x1078051a7,0x26);
  }
  return v20;
}
