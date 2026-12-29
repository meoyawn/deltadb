// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105e460c0
// Symbol: __RNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB5_12GitLogParser12handle_token
// Demangled: <deltadb::git::GitLogParser>::handle_token

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB5_12GitLogParser12handle_token(mut a0: *mut u64, mut a1: *mut i64, mut a2: u64, mut a3: i64, mut a4: u64) // return-dupe x3
{
  let mut v1: u8; // stack - 0x11f | w10 | w15 | w24 | w8
  let mut v2: u8; // w28
  let mut v3: u8; // stack - 0x167 | stack - 0xff | w24
  let mut v4: u8; // stack - 0x100 | stack - 0x10c | stack - 0x168 | stack - 0x230 | w23 | w27 | w8
  let mut v5: u8; // stack - 0x100 | w27
  let mut v6: u32; // w16
  let mut v7: [u8; 16]; // q0 | x1:x0
  let mut v8: [u8; 16]; // q0 | stack - 0x128 | stack - 0x130 | x1:x0
  let mut v9: [u8; 16]; // q1 | stack - 0x10c | stack - 0x110 | x1:x0
  let mut v10: [u8; 16]; // x1:x0
  let mut v11: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0xb0 | x1:x0
  let mut v12: u8; // stack - 0x141 | stack - 0x1f5
  let mut v13: [u8; 3]; // stack - 0x140 | stack - 0x1f4
  let mut v14: u32; // stack - 0x134 | stack - 0x1e8 | w8
  let mut v15: u32; // stack - 0x110 | stack - 0x208 | w25 | w26 | w9
  let mut v16: *mut *const (); // d0 | stack - 0x1c0 | stack - 0xd0
  let mut v17: *mut *const (); // q0 | stack - 0x1b8 | stack - 0xc8
  let mut v18: *mut *const (); // stack - 0x98 | x23
  let mut v19: [u8; 8]; // q0 | ram 0x106fe70e0 | stack - 0x120 | stack - 0x144 | w24 | w8 | x1:x0 | x22 | x24 | x8 | x9
  let mut v20: *mut *const (); // stack - 0x110 | stack - 0x120 | stack - 0x188 | stack - 0xa0 | x0 | x22 | x24 | x25 | x27 | x8
  let mut v21: *mut *const (); // stack - 0x118 | stack - 0x188 | stack - 0xa0 | x0 | x25 | x8
  let mut v22: u32; // stack - 0x110 | stack - 0x208 | w25 | w26 | w9
  let mut v23: *mut *const (); // stack - 0x108 | stack - 0x118 | stack - 0x120 | stack - 0x200 | stack - 0x210 | stack - 0x98 | x0 | x1 | x20 | x21 | x22 | x23 | x25 | x28 | x8 | x9
  let mut v24: i32; // stack - 0x13c | w0
  let mut v25: *mut *const (); // d0 | stack - 0x100 | stack - 0x110 | stack - 0x118 | stack - 0x1c0 | stack - 0xa0 | stack - 0xd0 | x11 | x8
  let mut v26: *mut i64; // d1 | stack - 0x168 | stack - 0x178 | x0 | x8
  let mut v27: bool; // tmpzr | zr
  let mut v28: i64; // stack - 0x108 | stack - 0x118 | stack - 0x238 | tmp_ldxn | x0 | x22 | x23 | x24 | x26 | x8
  let mut v29: i32; // w0
  let mut v30: *mut u8; // x0
  let mut v31: *mut u8; // x0
  let mut v32: *mut u8; // x0
  let mut v33: u64; // x1 | x10 | x13 | x9
  let mut v34: *mut i64; // x0 | x1 | x20 | x21 | x22
  let mut v35: u32; // stack - 0x10c | stack - 0x144 | stack - 0x1f8 | w8 | w9
  let mut v36: i64; // d1 | stack - 0x1b0 | stack - 0xc0 | x8
  let mut v37: i64; // q1 | stack - 0x1a8 | stack - 0xb8 | x11 | x25 | x8 | x9
  let mut v38: *mut [u8; 16]; // x8
  let mut v39: u64; // x1 | x8
  let mut v40: u64; // x1 | x10 | x13 | x9
  let mut v41: i64; // x11
  let mut v42: u32; // w10 | w11 | w12 | w16 | w23
  let mut v43: *mut i64; // x21
  let mut v44: [u8; 8]; // stack - 0x120 | x1 | x22 | x24
  let mut v45: *mut *const (); // stack - 0x108 | stack - 0x118 | stack - 0x120 | stack - 0x180 | stack - 0x188 | stack - 0x260 | stack - 0x98 | stack - 0xa0 | x0 | x1 | x13 | x20 | x21 | x22 | x25 | x26 | x27
  let mut v46: *mut *const (); // stack - 0x110 | stack - 0x118 | stack - 0x120 | stack - 0x210 | stack - 0xa0 | x0 | x20 | x22 | x23 | x24 | x25 | x8 | x9
  let mut v47: *mut *const (); // stack - 0x110 | stack - 0x118 | stack - 0x120 | stack - 0x180 | stack - 0x200 | stack - 0x98 | stack - 0xa0 | x0 | x20 | x22 | x23 | x24 | x25 | x26 | x28
  let mut v48: i64; // stack - 0x1f0 | stack - 0x90 | x1 | x24 | x26 | x28 | x8
  let mut v49: [u8; 16]; // x1:x0
  let mut v50: *mut *const (); // stack - 0x258 | x0
  let mut v51: i64; // d1 | stack - 0x1d0
  let mut v52: i64; // q1 | stack - 0x1c8
  let mut v53: i64; // d0 | stack - 0x1a0
  let mut v54: i64; // q0 | stack - 0x198
  let mut v55: *mut *const (); // stack - 0x170 | stack - 0x180 | stack - 0x98 | x1 | x22 | x26
  let mut v56: *mut *const (); // q1 | stack - 0x118 | stack - 0x170 | stack - 0x180 | x0 | x1 | x20 | x21
  let mut v57: *mut i64; // stack - 0x168 | stack - 0x178 | x0 | x9
  let mut v58: *mut *const (); // stack - 0x160 | x8
  let mut v59: u64; // stack - 0x158
  let mut v60: u16; // stack - 0x150
  let mut v61: u32; // stack - 0x11f | stack - 0x144 | stack - 0x1f5 | stack - 0x1f8 | w8 | w9
  let mut v62: [u8; 3]; // stack - 0x140 | stack - 0x1f4
  let mut v63: u32; // stack - 0x138 | w25
  let mut v64: u32; // stack - 0x134 | stack - 0x1e8 | w8
  let mut v65: i64; // stack - 0x130
  let mut v66: u64; // stack - 0x128
  let mut v67: u32; // stack - 0x10c | stack - 0x230 | w27 | w8
  let mut v68: *mut *const (); // d0 | q1 | stack - 0x108 | stack - 0x118 | stack - 0x98 | stack - 0xc8 | x1 | x10 | x21 | x25 | x9
  let mut v69: *mut *const (); // q0 | stack - 0x100 | stack - 0x110 | stack - 0x118 | stack - 0xd0 | stack - 0xfe | x11 | x8 | x9
  let mut v70: *mut *const (); // stack - 0xf8 | x10
  let mut v71: u64; // stack - 0x100 | stack - 0x110 | stack - 0xf0 | x8
  let mut v72: u64; // stack - 0xe8
  let mut v73: u8; // stack - 0xe0
  let mut v74: u16; // stack - 0xd8
  let mut v75: *mut *const (); // q0 | stack - 0x108 | stack - 0x118 | stack - 0x1b8 | stack - 0x98 | stack - 0xc8 | x23 | x9
  let mut v76: i64; // d0 | d1 | stack - 0x1b0 | stack - 0x90 | stack - 0xc0
  let mut v77: i64; // q0 | q1 | stack - 0x1a8 | stack - 0x88 | stack - 0xb8
  let mut v78: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x80 | stack - 0xb0
  let mut v79: *mut *const (); // stack - 0x108 | stack - 0x118 | stack - 0x180 | stack - 0x200 | stack - 0x210 | stack - 0x98 | x0 | x1 | x21 | x23 | x25 | x26 | x28 | x8 | x9
  let mut v80: i64; // d0 | stack - 0x1e0 | stack - 0x90 | x24
  let mut v81: i64; // q0 | stack - 0x1d8 | stack - 0x88
  let mut v82: [u8; 16]; // q0 | q1 | stack - 0x1d0 | stack - 0x80
  
  v43 = &mut a1[0x1a];
  v45 = *v43 as *mut *const ();
  v1 = *(&mut a1[0x19] as *mut u8);
  v2 = *((a1 as i64 + 0xc9) as *mut u8);
  v3 = *((a1 as i64 + 0xca) as *mut u8);
  v4 = *((a1 as i64 + 0xcb) as *mut u8);
  v5 = *((a1 as i64 + 0xcc) as *mut u8);
  v47 = a1[0x1b] as *mut *const ();
  *(&mut a1[0x19] as *mut u8) = 0;
  if v1 > 1 {
    if v1 != 2 {
      v20 = v45;
      v79 = v47;
      __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v19,a2,a3);
      if v19._0_8_ != 1 { // branch-flip
        v21 = v23;
        __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3new(v19,v23,CONCAT44(v67,v22),0,0x10993db70);
        v44 = v19._0_8_;
        v46 = v23;
        v56 = v23;
        if v19._0_8_ != 0xfffffffffffffffe {
          if v19._0_8_ != 0xffffffffffffffff { // branch-flip
            v23 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs82bWklYMk3w_3std4path4PathNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
            v19._0_8_ = &mut v21 as [u8; 8];
            v56 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109435c05,v19) as *mut *const ();
            if v44 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v44,1);
            }
          }
          else {
            v56 = CONCAT44(v67,v22) as *mut *const ();
            if v23 != core::ptr::null_mut__ {
              v11._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath8into_arc(v23,v56);
              v56 = SUB168(v11._0_16_,8);
              v26 = SUB168(v11._0_16_,0);
              if v26 != core::ptr::null_mut__ {
                v57 = CONCAT71(CONCAT61(v57._2_6_,v3),v4) as *mut i64;
                v21 = v45;
                v55 = v47;
                if *a1 != -1 {
                  v28 = a1[2];
                  if v28 == *a1 {
                    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(a1);
                  }
                  v38 = (a1[1] + v28 * 0x28) as *mut [u8; 16];
                  v7._8_8_ = v55 as u64;
                  v7._0_8_ = v21 as u64;
                  *(v38[2] as *mut *mut i64) = v57;
                  *v38 = v7._0_16_;
                  *(v38[1] as *mut *mut i64) = v26;
                  *(&mut v38[1][8] as *mut *mut *const ()) = v56;
                  a1[2] = v28 + 1;
                  /* kuna: unstructured goto to label_105e46414 */ panic!("kuna: unstructured goto to label_105e46414");
                }
                __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v19);
                v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(_git_log___raw__z_entry_appeared_before_commit_headernon_utf8_git_log_headermissing_commit_metadatamissing_commit_oidmissing_commit_timestampinvalid_timestampmissing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_,0x34,v19) as *mut *const ();
                v28 = *(v45 as *mut i64);
                *(v45 as *mut i64) = v28 + -1;
                LORelease();
                if v28 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v21);
                }
                v28 = *v26;
                *v26 = v28 + -1;
                LORelease();
                if v28 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v26);
                }
                /* kuna: unstructured goto to label_105e465ac */ panic!("kuna: unstructured goto to label_105e465ac");
              }
            }
          }
        }
      }
      else {
        v56 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3str5error9Utf8ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(&mut v23,_non_utf8_git_pathgit_log___raw__z_entry_appeared_before_commit_headernon_utf8_git_log_headermissing_commit_metadatamissing_commit_oidmissing_commit_timestampinvalid_timestampmissing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_,0x11) as *mut *const ();
      }
      *a0 = 0xfffffffffffffffe;
      a0[1] = v56 as u64;
      v28 = *(v45 as *mut i64);
      *(v45 as *mut i64) = v28 + -1;
      LORelease();
      if v28 != 1 {
        return;
      }
      DataMemoryBarrier(2,1); // return-dupe
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v20);
      return;
    }
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v19,a2,a3);
    if v19._0_8_ != 1 { // branch-flip
      v55 = CONCAT44(v67,v22) as *mut *const ();
      v21 = v23;
      __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3new(v19,v23,v55,0,0x10993db70);
      v44 = v19._0_8_;
      v47 = v23;
      v45 = v23;
      if v19._0_8_ != 0xfffffffffffffffe {
        if v19._0_8_ != 0xffffffffffffffff { // branch-flip
          v23 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs82bWklYMk3w_3std4path4PathNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
          v19._0_8_ = &mut v21 as [u8; 8];
          v45 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109435c05,v19) as *mut *const ();
          if v44 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v44,1);
          }
        }
        else {
          v45 = CONCAT44(v67,v22) as *mut *const ();
          if v23 != core::ptr::null_mut__ {
            v19._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath8into_arc(v23,v45);
            v45 = SUB168(v19._0_16_,8);
            v47 = SUB168(v19._0_16_,0);
            if v47 != core::ptr::null_mut__ {
              v79 = v45;
              v20 = v47;
              if v2 & 1 != 0 {
                if *(&mut a1[0x19] as *mut u8) == 0x3 {
                  v28 = *(*v43 as *mut i64);
                  *(*v43 as *mut i64) = v28 + -1;
                  LORelease();
                  if v28 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v43);
                  }
                }
                *(&mut a1[0x19] as *mut u16) = 0x103;
                *((a1 as i64 + 0xca) as *mut u8) = v3;
                *((a1 as i64 + 0xcb) as *mut u8) = v4;
                *((a1 as i64 + 0xcc) as *mut u8) = v5;
                a1[0x1a] = v47 as i64;
                a1[0x1b] = v45 as i64;
                /* kuna: unstructured goto to label_105e46650 */ panic!("kuna: unstructured goto to label_105e46650");
              }
              v22 = SUB164(v19._0_16_,0);
              v15 = v22;
              v67 = SUB164(v19._0_16_,4);
              v35 = v67;
              v68 = v45;
              if v5 != 0xff { // branch-flip
                v28 = *(v47 as *mut i64);
                *(v47 as *mut i64) = v28 + 1;
                if (v28 < 0 || (v28 = *(v47 as *mut i64), *(v47 as *mut i64) = v28 + 1, v28 < 0)) {
                  (*(SoftwareBreakpoint(1,0x105e46b78) as *mut *const ()))(); // jump-as-call, return-dupe
                  return;
                }
                v69 = CONCAT62(v69._2_6_,0x200) as *mut *const ();
                v69 = CONCAT71(v69._1_7_,v5) as *mut *const ();
                v34 = core::ptr::null_mut__;
                if *a1 != -1 {
                  v34 = a1;
                }
                v11._0_16_ = __RINvXs_NtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6option6OptionQNtNtCs3D23YHuNlAj_7deltadb3git18GitCommitWithDiffsEINtB7_7ContextB1c_NtNtBF_7convert10InfallibleE7contextReEB1h_(v34,_git_log___raw__z_entry_appeared_before_commit_headernon_utf8_git_log_headermissing_commit_metadatamissing_commit_oidmissing_commit_timestampinvalid_timestampmissing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_,0x34);
                v34 = SUB168(v11._0_16_,8);
                if SUB168(v11._0_16_,0) == 1 {
                  v28 = *(v47 as *mut i64);
                  *(v47 as *mut i64) = v28 + -1;
                  LORelease();
                  if v28 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v19);
                  }
                  v28 = *(CONCAT44(v67,v22) as *mut i64);
                  *(CONCAT44(v67,v22) as *mut i64) = v28 + -1;
                  LORelease();
                  if v28 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v22);
                  }
                  *a0 = 0xfffffffffffffffe;
                  a0[1] = v34 as u64;
                  v28 = *(v20 as *mut i64);
                  *(v20 as *mut i64) = v28 + -1;
                  LORelease();
                  if v28 != 1 {
                    return;
                  }
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v20);
                  return;
                }
                v28 = v34[2];
                if v28 == *v34 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(v34);
                }
                v38 = (v34[1] + v28 * 0x28) as *mut [u8; 16];
                v9._4_4_ = v67;
                v9._0_4_ = v22;
                v9._8_8_ = v68 as u64;
                *(v38[2] as *mut *mut *const ()) = v69;
                *v38 = v19._0_16_;
                v38[1] = v9._0_16_;
                v34[2] = v28 + 1;
                v10._8_8_ = 0;
                v10._0_8_ = v23 as u64;
                v19._0_16_ = v10._0_16_ << 0x40;
                v69 = (CONCAT71(((v69 as u64) >> 8) as [u8; 7],v4) & 0xffffffffffff00ff) as *mut *const ();
                v22 = v15;
                v67 = v35;
                v68 = v45;
                v28 = __RNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB5_12GitLogParser10push_entry(a1,v19);
                if v28 != 0 {
                  v39 = 0xfffffffffffffffe;
                  a0[1] = v28;
                  /* kuna: unstructured goto to label_105e47048 */ panic!("kuna: unstructured goto to label_105e47048");
                }
              }
              else {
                if 2 <= v3 as u32 - 1 { // branch-flip
                  v46 = core::ptr::null_mut__;
                }
                else {
                  v28 = *(v47 as *mut i64);
                  *(v47 as *mut i64) = v28 + 1;
                  v46 = v47;
                  if v28 <= -1 {
                    (*(SoftwareBreakpoint(1,0x105e46b78) as *mut *const ()))();
                    return;
                  }
                }
                v23 = v45;
                v19._0_8_ = v46 as [u8; 8];
                v69 = CONCAT71(CONCAT61(v69._2_6_,v3),v4) as *mut *const ();
                v34 = core::ptr::null_mut__;
                if *a1 != -1 {
                  v34 = a1;
                }
                v11._0_16_ = __RINvXs_NtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6option6OptionQNtNtCs3D23YHuNlAj_7deltadb3git18GitCommitWithDiffsEINtB7_7ContextB1c_NtNtBF_7convert10InfallibleE7contextReEB1h_(v34,_git_log___raw__z_entry_appeared_before_commit_headernon_utf8_git_log_headermissing_commit_metadatamissing_commit_oidmissing_commit_timestampinvalid_timestampmissing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_,0x34);
                v34 = SUB168(v11._0_16_,8);
                if SUB168(v11._0_16_,0) == 1 {
                  if v46 != core::ptr::null_mut__ {
                    v28 = *(v46 as *mut i64);
                    *(v46 as *mut i64) = v28 + -1;
                    LORelease();
                    if v28 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v19);
                    }
                  }
                  v28 = *(CONCAT44(v67,v22) as *mut i64);
                  *(CONCAT44(v67,v22) as *mut i64) = v28 + -1;
                  LORelease();
                  if v28 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v22);
                  }
                  v39 = 0xfffffffffffffffe;
                  a0[1] = v34 as u64;
                  /* kuna: unstructured goto to label_105e47048 */ panic!("kuna: unstructured goto to label_105e47048");
                }
                v28 = v34[2];
                if v28 == *v34 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(v34);
                }
                v38 = (v34[1] + v28 * 0x28) as *mut [u8; 16];
                *(v38[2] as *mut *mut *const ()) = v69;
                *v38 = v19._0_16_;
                *(v38[1] as *mut u64) = CONCAT44(v67,v22);
                *(&mut v38[1][8] as *mut *mut *const ()) = v68;
                v34[2] = v28 + 1;
              }
// label_105e46414:
              if *(&mut a1[0x19] as *mut u8) == 0x3 {
                v28 = *(*v43 as *mut i64);
                *(*v43 as *mut i64) = v28 + -1;
                LORelease();
                if v28 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v43);
                }
              }
              *(&mut a1[0x19] as *mut u8) = 1;
              /* kuna: unstructured goto to label_105e46650 */ panic!("kuna: unstructured goto to label_105e46650");
            }
          }
        }
      }
    }
    else {
      v45 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3str5error9Utf8ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(&mut v23,_non_utf8_git_pathgit_log___raw__z_entry_appeared_before_commit_headernon_utf8_git_log_headermissing_commit_metadatamissing_commit_oidmissing_commit_timestampinvalid_timestampmissing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_,0x11) as *mut *const ();
    }
    v39 = 0xfffffffffffffffe;
    a0[1] = v45 as u64;
    /* kuna: unstructured goto to label_105e47048 */ panic!("kuna: unstructured goto to label_105e47048");
  }
  if v1 != 0 { // branch-flip
    if a3 == 0 {
      __RNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB5_12GitLogParser14finish_current(a0,a1,a4); // tail-call
      return;
    }
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v19,a2,a3);
    if v19._0_8_ != 1 { // branch-flip
      v68 = CONCAT44(v67,v22) as u64;
      v33 = 0;
      loop {
        v40 = v33;
        v69 = v23;
        if v40 as *mut *const () == v68 {
          /* kuna: unstructured goto to label_105e464bc */ panic!("kuna: unstructured goto to label_105e464bc");
        }
        v45 = &mut (&mut v23[v40])[1];
        v1 = v23[v40] as u8;
        v42 = v1 as u32;
        if (v1 as u8) <= 0xff {
          if 0xe0 <= v42 { // branch-flip
            v6 = v23[v40 + 2] as u8 & 0x3f | (v23[v40 + 1] as u8 & 0x3f) << 6;
            if 0xf0 <= v42 { // branch-flip
              v45 = &mut v23[v40 + 4];
              v42 = v23[v40 + 3] as u8 & 0x3f | v6 << 6 | (v42 & 7) << 0x12;
            }
            else {
              v45 = &mut v23[v40 + 3];
              v42 = v6 | (v42 & 0x1f) << 0xc;
            }
          }
          else {
            v45 = &mut v23[v40 + 2];
            v42 = v23[v40 + 1] as u8 & 0x3f | (v42 & 0x1f) << 6;
          }
        }
        v33 = v45 as i64 - v23 as i64;
        if !(v42 == 10) {
          break;
        }
      }
      v27 = v23[v40] != 0x3a;
      v69 = &mut (&mut v23[v40])[1];
      if v27 {
        v69 = v23;
      }
      v33 = 0;
      if !v27 {
        v33 = !v40;
      }
      v68 = (v68 as i64 + v33) as u64;
// label_105e464bc:
      v70 = &mut v69[v68 as i64];
      v11._8_8_ = 0;
      v11._0_8_ = v68 as u64;
      v19._0_16_ = v11._0_16_ << 0x40;
      v67 = ((v69 as u64) >> 0x20) as u32;
      v22 = SUB84(v69,0);
      v71 = 0;
      v72 = CONCAT62(v72._2_6_,1);
      v25 = v69;
      v75 = v68;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCs3D23YHuNlAj_7deltadb(&mut v21,v19);
      if 5 <= v26 { // branch-flip
        v45 = v55;
        v20 = *(&mut v55[0x40] as *mut *mut *const ());
        v79 = *(&mut v55[0x48] as *mut *mut *const ());
        if v79 != core::ptr::null_mut__ { // branch-flip
          v1 = *v20 as u8;
          if v1 != 0x43 { // branch-flip
            v42 = 0xff000100;
            if v1 == 0x52 {
              v42 = 0xff000301;
              /* kuna: unstructured goto to label_105e46570 */ panic!("kuna: unstructured goto to label_105e46570");
            }
            if v79 != 0x1 as *mut *const () {
              /* kuna: unstructured goto to label_105e46b08 */ panic!("kuna: unstructured goto to label_105e46b08");
            }
            if v1 <= 0x4c {
              if v1 == 0x41 {
                v42 = 0xff000000;
                /* kuna: unstructured goto to label_105e46570 */ panic!("kuna: unstructured goto to label_105e46570");
              }
              if v1 != 0x44 {
                /* kuna: unstructured goto to label_105e46b08 */ panic!("kuna: unstructured goto to label_105e46b08");
              }
              v42 = 0xff000200;
              __RNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB5_12GitLogParser14parse_raw_mode(v19,*(v55 as *mut u64),*(&mut v55[8] as *mut u64));
              /* kuna: unstructured goto to label_105e465f4 */ panic!("kuna: unstructured goto to label_105e465f4");
            }
            if v1 == 0x4d {
              /* kuna: unstructured goto to label_105e46570 */ panic!("kuna: unstructured goto to label_105e46570");
            }
            if v1 != 0x54 {
              /* kuna: unstructured goto to label_105e46b08 */ panic!("kuna: unstructured goto to label_105e46b08");
            }
            __RNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB5_12GitLogParser14parse_raw_mode(v19,*(v55 as *mut u64),*(&mut v55[8] as *mut u64));
            if v19[0] != 0x1 {
              v42 = (v19[1] as u32) << 0x18;
              /* kuna: unstructured goto to label_105e46570 */ panic!("kuna: unstructured goto to label_105e46570");
            }
          }
          else {
            v42 = 0xff000001;
// label_105e46570:
            __RNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB5_12GitLogParser14parse_raw_mode(v19,*(&mut v45[0x10] as *mut u64),*(&mut v45[0x18] as *mut u64));
// label_105e465f4:
            if v19[0] & 1 == 0 {
              v1 = v19[1];
              if v21 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,(v21 as i64) << 4,8);
              }
              if *(&mut a1[0x19] as *mut u8) == 0x3 {
                v28 = *(*v43 as *mut i64);
                *(*v43 as *mut i64) = v28 + -1;
                LORelease();
                if v28 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v43);
                }
              }
              *(&mut a1[0x19] as *mut u8) = 2;
              *((a1 as i64 + 0xc9) as *mut u32) = v42 | (v1 as u32) << 0x10;
              /* kuna: unstructured goto to label_105e46650 */ panic!("kuna: unstructured goto to label_105e46650");
            }
          }
          v47 = v23;
        }
        else {
// label_105e46b08:
          v23 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
          v19._0_8_ = &mut v20 as [u8; 8];
          v47 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094370e5,v19) as *mut *const ();
        }
      }
      else {
        v23 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
        v19._0_8_ = &mut v25 as [u8; 8];
        v47 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109437108,v19) as *mut *const ();
      }
      if v21 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,(v21 as i64) << 4,8);
      }
    }
    else {
      v47 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3str5error9Utf8ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(&mut v23,_non_utf8_git_log_raw_metadataincomplete_git_log___raw__z_entryvar_l_,0x1d) as *mut *const ();
    }
// label_105e465ac:
    v39 = 0xfffffffffffffffe;
    a0[1] = v47 as u64;
  }
  else {
    if a3 != 0 {
      __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v19,a2,a3);
      if v19._0_8_ != 1 { // branch-flip
        v45 = v23;
        v28 = CONCAT44(v67,v22);
        v23 = v28 as *mut *const ();
        v19._0_8_ = v45 as [u8; 8];
        v67 = 0;
        v22 = 0;
        v70 = CONCAT71(v70._1_7_,1) as *mut *const ();
        v69 = 0x1f0000001f as *mut *const ();
        v68 = v28 as *mut *const ();
        __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v20,v19);
        if v20 as u64 & 1 != 0 { // branch-flip
          v48 = v80;
          v11._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs3D23YHuNlAj_7deltadb(v45,v79);
          v55 = SUB168(v11._0_16_,8);
          v26 = SUB168(v11._0_16_,0);
          v58 = (v26 as i64 + v55 as i64) as *mut *const ();
          v21 = core::ptr::null_mut__;
          v59 = 0;
          v60 = 1;
          v56 = v55;
          v57 = v26;
          v11._0_16_ = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs3D23YHuNlAj_7deltadb(&mut v21);
          if SUB168(v11._0_16_,0) != 0 {
            __RNvXsp_NtCs3D23YHuNlAj_7deltadb3gitNtB5_9CommitOidNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(SUB168(v11._0_16_,0),SUB168(v11._0_16_,8));
            v47 = v23;
            if v19[0] == 0x1 {
              v79 = v23;
              /* kuna: unstructured goto to label_105e47040 */ panic!("kuna: unstructured goto to label_105e47040");
            }
            v15 = v22;
            v62 = SUB163(v19._0_16_,5);
            v4 = v67 as u8;
            v61 = v19._1_4_;
            v11._0_16_ = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs3D23YHuNlAj_7deltadb(&mut v21);
            v33 = SUB168(v11._0_16_,8);
            v31 = SUB168(v11._0_16_,0);
            if v31 == core::ptr::null_mut__ {
              __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v19);
              v32 = _missing_commit_timestampinvalid_timestampmissing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_;
              v39 = 0x18;
              /* kuna: unstructured goto to label_105e46b50 */ panic!("kuna: unstructured goto to label_105e46b50");
            }
            v40 = v33 - 1;
            if v40 != 0 { // branch-flip
              if v33 != 0 {
                v1 = *v31;
// label_105e46670:
                if v1 != 0x2d { // branch-flip
                  if v1 == 0x2b {
                    v31 = &mut v31[1];
                    v33 = v40;
                  }
                  if 0x10 <= v33 {
                    v36 = 0;
// label_105e467f8:
                    v37 = v36 * 10;
                    if SUB168(SEXT816(v36) * SEXT816(10),8) != v37 >> 0x3f {
                      v35 = 2;
// label_105e47080:
                      if 10 <= *v31 as u32 - 0x30 {
                        v35 = 1;
                      }
                      /* kuna: unstructured goto to label_105e46d08 */ panic!("kuna: unstructured goto to label_105e46d08");
                    }
                    v30 = &mut v31[1];
                    v42 = *v31 as u32 - 0x30;
                    if 9 < v42 {
                      /* kuna: unstructured goto to label_105e46cbc */ panic!("kuna: unstructured goto to label_105e46cbc");
                    }
                    v36 = v37 + v42 as u64;
                    if !SCARRY8(v37,v42 as u64) {
                      /* kuna: unstructured goto to label_105e46824 */ panic!("kuna: unstructured goto to label_105e46824");
                    }
                    v35 = 2;
                    /* kuna: unstructured goto to label_105e46d08 */ panic!("kuna: unstructured goto to label_105e46d08");
                  }
                  v36 = 0;
                  while v33 != 0 {
                    v30 = &mut v31[1];
                    if 9 < *v31 as u32 - 0x30 {
                      /* kuna: unstructured goto to label_105e46cbc */ panic!("kuna: unstructured goto to label_105e46cbc");
                    }
                    v36 = v36 * 10 + (*v31 as u32 - 0x30) as u64;
                    v33 -= 1;
                    v31 = v30;
                  }
                }
                else if 0x11 <= v33 { // branch-flip
                  v36 = 0;
                  v31 = &mut v31[1];
                  loop {
                    v37 = v36 * 10;
                    if SUB168(SEXT816(v36) * SEXT816(10),8) != v37 >> 0x3f {
                      v35 = 3;
                      /* kuna: unstructured goto to label_105e47080 */ panic!("kuna: unstructured goto to label_105e47080");
                    }
                    v30 = &mut v31[1];
                    v42 = *v31 as u32 - 0x30;
                    if 9 < v42 {
                      /* kuna: unstructured goto to label_105e46cbc */ panic!("kuna: unstructured goto to label_105e46cbc");
                    }
                    v36 = v37 - v42 as u64;
                    if SBORROW8(v37,v42 as u64) {
                      v35 = 3;
                      /* kuna: unstructured goto to label_105e46d08 */ panic!("kuna: unstructured goto to label_105e46d08");
                    }
                    v40 -= 1;
                    v31 = v30;
                    if !(v40 != 0) {
                      break;
                    }
                  }
                }
                else {
                  v36 = 0;
                  v31 = &mut v31[1];
                  while v40 != 0 {
                    v30 = &mut v31[1];
                    if 9 < *v31 as u32 - 0x30 {
                      /* kuna: unstructured goto to label_105e46cbc */ panic!("kuna: unstructured goto to label_105e46cbc");
                    }
                    v36 = v36 * 10 - (*v31 as u32 - 0x30) as u64;
                    v40 -= 1;
                    v31 = v30;
                  }
                }
// label_105e468a4:
                v41 = v36 % 0x15180;
                v36 = v36 / 0x15180 + (v41 >> 0x3f);
                v37 = v41 + 0x15180;
                if 0 <= v41 {
                  v37 = v41;
                }
                if (0xffffffff00000000 <= ((v36 - 0x7ff506c5) as u64) && (v29 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate25from_num_days_from_ce_opt(v36 as i32 + 0xaf93b), v29 != 0)) {
                  v24 = v29;
                  v63 = v37 as u32;
                  v64 = 0;
                }
                else {
                  __RNvXs0_NtCs77YXHQgQ0SS_6chrono8datetimeINtB5_8DateTimeNtNtNtB7_6offset3utc3UtcENtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v24);
                }
                __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapNtNtNtB6_3str4iter15SplitWhitespaceNCNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB1N_12GitLogParser12parse_header0ENtB1N_9CommitOidINtNtB6_6result6ResultNtNtB6_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorENCINvXso_B38_IB36_INtCsbBzRLphz2l6_8smallvec8SmallVecAB2P_j1_EB3S_EINtNtNtB4_6traits7collect12FromIteratorIB36_B2P_B3S_EE9from_iterBQ_E0B4E_EB1P_(v19,&mut v21);
                v46 = v23;
                if v19._0_8_ == 1 {
                  v79 = v23;
                  /* kuna: unstructured goto to label_105e47040 */ panic!("kuna: unstructured goto to label_105e47040");
                }
                v71 = v28 - v48;
                v28 = CONCAT44(v67,v22);
                v65 = v68 as i64;
                v66 = v69 as u64;
                v67 = (v71 >> 0x20) as u32;
                v22 = v71 as u32;
                v70 = core::ptr::null_mut__;
                v72 = 0x1f0000001f;
                v73 = 1;
                v74 = 1;
                v19._0_16_ = dat_106fe70e0;
                v68 = &mut v45[v48];
                v69 = v71 as *mut *const ();
                v11._0_16_ = __RNvMsf_NtNtCs8Mbv00yxnRz_4core3str4iterINtB5_13SplitInternalcE4nextCs3D23YHuNlAj_7deltadb(v19 as u64 | 8);
                if SUB168(v11._0_16_,0) != 0 { // branch-flip
                  if v19._0_8_ == 0 {
// label_105e46d40:
                    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v20);
                    v32 = _missing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_;
                    v39 = 0x14;
                    /* kuna: unstructured goto to label_105e46e34 */ panic!("kuna: unstructured goto to label_105e46e34");
                  }
                  if v19._0_8_ as i64 + -1 == 0 {
                    if (v74 & 0x100 == 0 && ((v74 & 1 != 0 || (CONCAT44(v67,v22) as *mut *const () != v23)))) {
                      /* kuna: unstructured goto to label_105e46d98 */ panic!("kuna: unstructured goto to label_105e46d98");
                    }
                    /* kuna: unstructured goto to label_105e46d40 */ panic!("kuna: unstructured goto to label_105e46d40");
                  }
                  v19._0_8_ = (v19._0_8_ as i64 + -1) as [u8; 8];
                  v8._0_16_ = __RNvMsf_NtNtCs8Mbv00yxnRz_4core3str4iterINtB5_13SplitInternalcE4nextCs3D23YHuNlAj_7deltadb(v19 as u64 | 8);
                  if SUB168(v8._0_16_,0) == 0 {
                    /* kuna: unstructured goto to label_105e46d40 */ panic!("kuna: unstructured goto to label_105e46d40");
                  }
                  if v19._0_8_ == 0 {
// label_105e46d98:
                    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v20);
                    v32 = _missing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_;
                    /* kuna: unstructured goto to label_105e46da8 */ panic!("kuna: unstructured goto to label_105e46da8");
                  }
                  if v19._0_8_ as i64 + -1 == 0 {
                    if (v74 & 0x100 == 0 && ((v74 & 1 != 0 || (CONCAT44(v67,v22) as *mut *const () != v23)))) {
                      /* kuna: unstructured goto to label_105e46dd0 */ panic!("kuna: unstructured goto to label_105e46dd0");
                    }
                    /* kuna: unstructured goto to label_105e46d98 */ panic!("kuna: unstructured goto to label_105e46d98");
                  }
                  v19._0_8_ = (v19._0_8_ as i64 + -1) as [u8; 8];
                  v7._0_16_ = __RNvMsf_NtNtCs8Mbv00yxnRz_4core3str4iterINtB5_13SplitInternalcE4nextCs3D23YHuNlAj_7deltadb(v19 as u64 | 8);
                  if SUB168(v7._0_16_,0) == 0 {
                    /* kuna: unstructured goto to label_105e46d98 */ panic!("kuna: unstructured goto to label_105e46d98");
                  }
                  if v19._0_8_ == 0 {
// label_105e46dd0:
                    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v20);
                    v32 = _missing_committer_namemissing_committer_emailmissing_committer_date_;
// label_105e46e2c:
                    v39 = 0x16;
                    /* kuna: unstructured goto to label_105e46e34 */ panic!("kuna: unstructured goto to label_105e46e34");
                  }
                  if v19._0_8_ as i64 + -1 == 0 {
                    if (v74 & 0x100 == 0 && ((v74 & 1 != 0 || (CONCAT44(v67,v22) as *mut *const () != v23)))) {
                      /* kuna: unstructured goto to label_105e46e00 */ panic!("kuna: unstructured goto to label_105e46e00");
                    }
                    /* kuna: unstructured goto to label_105e46dd0 */ panic!("kuna: unstructured goto to label_105e46dd0");
                  }
                  v19._0_8_ = (v19._0_8_ as i64 + -1) as [u8; 8];
                  v9._0_16_ = __RNvMsf_NtNtCs8Mbv00yxnRz_4core3str4iterINtB5_13SplitInternalcE4nextCs3D23YHuNlAj_7deltadb(v19 as u64 | 8);
                  if SUB168(v9._0_16_,0) == 0 {
                    /* kuna: unstructured goto to label_105e46dd0 */ panic!("kuna: unstructured goto to label_105e46dd0");
                  }
                  if v19._0_8_ == 0 {
// label_105e46e00:
                    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v20);
                    v32 = _missing_committer_emailmissing_committer_date_;
                    v39 = 0x17;
                    /* kuna: unstructured goto to label_105e46e34 */ panic!("kuna: unstructured goto to label_105e46e34");
                  }
                  if v19._0_8_ as i64 + -1 == 0 {
                    if (v74 & 0x100 == 0 && ((v74 & 1 != 0 || (CONCAT44(v67,v22) as *mut *const () != v23)))) {
                      /* kuna: unstructured goto to label_105e46e1c */ panic!("kuna: unstructured goto to label_105e46e1c");
                    }
                    /* kuna: unstructured goto to label_105e46e00 */ panic!("kuna: unstructured goto to label_105e46e00");
                  }
                  v19._0_8_ = (v19._0_8_ as i64 + -1) as [u8; 8];
                  v10._0_16_ = __RNvMsf_NtNtCs8Mbv00yxnRz_4core3str4iterINtB5_13SplitInternalcE4nextCs3D23YHuNlAj_7deltadb(v19 as u64 | 8);
                  if SUB168(v10._0_16_,0) == 0 {
                    /* kuna: unstructured goto to label_105e46e00 */ panic!("kuna: unstructured goto to label_105e46e00");
                  }
                  if v19._0_8_ as i64 + -1 != 0 {
                    if v19._0_8_ != 0 {
                      v19._0_8_ = (v19._0_8_ as i64 + -1) as [u8; 8];
                      v49 = __RNvMsf_NtNtCs8Mbv00yxnRz_4core3str4iterINtB5_13SplitInternalcE4nextCs3D23YHuNlAj_7deltadb(v19 as u64 | 8);
                      v48 = SUB168(v49,8);
                      v45 = SUB168(v49,0);
                      if v45 != core::ptr::null_mut__ {
                        v44 = v19._0_8_; // branch-flip
                        if v19._0_8_ != 0 {
                          if v19._0_8_ as i64 + -1 != 0 { // branch-flip
                            v19._0_8_ = (v19._0_8_ as i64 + -1) as [u8; 8];
                            v49 = __RNvMsf_NtNtCs8Mbv00yxnRz_4core3str4iterINtB5_13SplitInternalcE4nextCs3D23YHuNlAj_7deltadb(v19 as u64 | 8);
                            v44 = SUB168(v49,8);
                            v50 = SUB168(v49,0);
                          }
                          else if v74 & 0x100 != 0 { // branch-flip
                            v50 = core::ptr::null_mut__;
                          }
                          else if (v74 & 1 != 0 || (CONCAT44(v67,v22) as *mut *const () != v23)) {
                            v44 = ((CONCAT44(v67,v22) as *mut *const ()) as i64 - v23 as i64) as i64;
                            v50 = &mut v68[v23 as i64];
                          }
                          else {
                            v50 = core::ptr::null_mut__;
                          }
                          if v50 != core::ptr::null_mut__ { // branch-flip
                          }
                          else {
                            v50 = 0x1 as *mut *const ();
                            v44 = 0 as [u8; 8];
                          }
                        }
                        else {
                          v50 = 0x1 as *mut *const ();
                        }
                        /* kuna: unstructured goto to label_105e46e88 */ panic!("kuna: unstructured goto to label_105e46e88");
                      }
                    }
// label_105e46e1c:
                    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v20);
                    v32 = _missing_committer_date_;
                    /* kuna: unstructured goto to label_105e46e2c */ panic!("kuna: unstructured goto to label_105e46e2c");
                  }
                  if (v74 & 0x100 != 0 || ((v74 & 1 == 0 && (CONCAT44(v67,v22) as *mut *const () == v23)))) {
                    /* kuna: unstructured goto to label_105e46e1c */ panic!("kuna: unstructured goto to label_105e46e1c");
                  }
                  v44 = 0;
                  v48 = (CONCAT44(v67,v22) as *mut *const ()) as i64 - v23 as i64;
                  v45 = &mut v68[v23 as i64];
                  v50 = 0x1 as *mut *const ();
// label_105e46e88:
                  __RNvNtCs3D23YHuNlAj_7deltadb3git18parse_raw_identity(&mut v20,SUB168(v11._0_16_,0),SUB168(v11._0_16_,8),SUB168(v8._0_16_,0),SUB168(v8._0_16_,8),SUB168(v7._0_16_,0),SUB168(v7._0_16_,8));
                  if v20 != core::ptr::null_mut__ {
                    v76 = v80;
                    v77 = v81;
                    v78._0_16_ = v82._0_16_;
                    v25 = v20;
                    v75 = v79;
                    __RNvNtCs3D23YHuNlAj_7deltadb3git18parse_raw_identity(&mut v20,SUB168(v9._0_16_,0),SUB168(v9._0_16_,8),SUB168(v10._0_16_,0),SUB168(v10._0_16_,8),v45,v48);
                    v18 = v79;
                    v45 = v20;
                    if v20 != core::ptr::null_mut__ {
                      v8._0_16_ = __RNvMsq_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE15copy_from_sliceCs3D23YHuNlAj_7deltadb(v50,v44);
                      v11._0_16_ = v78._0_16_;
                      v37 = v77;
                      v36 = v76;
                      v17 = v75;
                      v16 = v25;
                      v14 = v64;
                      v13 = v62;
                      v35 = v61;
                      v12 = v61._3_1_;
                      v48 = CONCAT44(v63,v24);
                      if *a1 != -1 {
                        if 2 <= (a1[0x11] as u64) {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x12],a1[0x11] * 0x14,1);
                        }
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb3git17GitCommitMetadataEBF_(&mut a1[3]);
                        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb3git12GitDiffEntryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(a1);
                        if *a1 != 0 {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],*a1 * 0x28,8);
                        }
                      }
                      a1[3] = v16 as i64;
                      a1[4] = v17 as i64;
                      a1[5] = v36;
                      a1[6] = v37;
                      v53 = SUB168(v11._0_16_,0);
                      v54 = SUB168(v11._0_16_,8);
                      a1[7] = v53;
                      a1[8] = v54;
                      v51 = SUB168(v82._0_16_,0);
                      v52 = SUB168(v82._0_16_,8);
                      a1[0xb] = v80;
                      a1[0xc] = v81;
                      *a1 = 0;
                      a1[1] = 8;
                      a1[2] = 0;
                      a1[9] = v45 as i64;
                      a1[10] = v18 as i64;
                      a1[0xd] = v51;
                      a1[0xe] = v52;
                      a1[0xf] = SUB168(v8._0_16_,0);
                      a1[0x10] = SUB168(v8._0_16_,8);
                      a1[0x11] = v46 as i64;
                      a1[0x12] = v28;
                      v8._8_8_ = v66;
                      v8._0_8_ = v65;
                      *(&mut a1[0x13] as *mut [u8; 16]) = v8._0_16_;
                      a1[0x15] = v48;
                      *(&mut a1[0x16] as *mut u32) = v14;
                      *((a1 as i64 + 0xb4) as *mut u32) = v35;
                      *((a1 as i64 + 0xb7) as *mut u32) = CONCAT31(v13,v12);
                      *((a1 as i64 + 0xbb) as *mut *mut *const ()) = v47;
                      *((a1 as i64 + 199) as *mut u8) = v4;
                      *((a1 as i64 + 0xc3) as *mut u32) = v15;
                      /* kuna: unstructured goto to label_105e46414 */ panic!("kuna: unstructured goto to label_105e46414");
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb3git11GitIdentityEBF_(&mut v25);
                  }
                }
                else {
                  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v20);
                  v32 = _missing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_;
// label_105e46da8:
                  v39 = 0x13;
// label_105e46e34:
                  v79 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(v32,v39,&mut v20) as *mut *const ();
                }
                if (0x2 as *mut *const ()) <= v46 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v46 as i64 * 0x14,1);
                }
                /* kuna: unstructured goto to label_105e47040 */ panic!("kuna: unstructured goto to label_105e47040");
              }
              v35 = 0;
            }
            else {
              v1 = *v31;
              v35 = 1;
              if (v1 != 0x2b && (v1 != 0x2d)) {
                /* kuna: unstructured goto to label_105e46670 */ panic!("kuna: unstructured goto to label_105e46670");
              }
            }
// label_105e46d08:
            v79 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3num5error13ParseIntErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(v35,_invalid_timestampmissing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_,0x11) as *mut *const ();
            /* kuna: unstructured goto to label_105e47040 */ panic!("kuna: unstructured goto to label_105e47040");
          }
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v19);
          v32 = _missing_commit_oidmissing_commit_timestampinvalid_timestampmissing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_;
          v39 = 0x12;
        }
        else {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v19);
          v32 = _missing_commit_metadatamissing_commit_oidmissing_commit_timestampinvalid_timestampmissing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_;
          v39 = 0x17;
        }
// label_105e46b50:
        v79 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(v32,v39,v19) as *mut *const ();
      }
      else {
        v79 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3str5error9Utf8ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(&mut v23,_non_utf8_git_log_headermissing_commit_metadatamissing_commit_oidmissing_commit_timestampinvalid_timestampmissing_author_namemissing_author_emailmissing_author_datemissing_committer_namemissing_committer_emailmissing_committer_date_,0x17) as *mut *const ();
      }
// label_105e47040:
      v39 = 0xfffffffffffffffe;
      a0[1] = v79 as u64;
      /* kuna: unstructured goto to label_105e47048 */ panic!("kuna: unstructured goto to label_105e47048");
    }
// label_105e46650:
    v39 = 0xffffffffffffffff;
  }
// label_105e47048:
  *a0 = v39;
  return;
// label_105e46824:
  v33 -= 1;
  v31 = v30;
  if v33 == 0 {
    /* kuna: unstructured goto to label_105e468a4 */ panic!("kuna: unstructured goto to label_105e468a4");
  }
  /* kuna: unstructured goto to label_105e467f8 */ panic!("kuna: unstructured goto to label_105e467f8");
// label_105e46cbc:
  v35 = 1;
  /* kuna: unstructured goto to label_105e46d08 */ panic!("kuna: unstructured goto to label_105e46d08");
}