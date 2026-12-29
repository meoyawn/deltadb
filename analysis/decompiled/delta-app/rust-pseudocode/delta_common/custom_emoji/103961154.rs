// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::custom_emoji::CustomEmojiPresentation>::renderer
// Address: 0x103961154; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs5yj3heXl1W2_12delta_common12custom_emojiNtB2_23CustomEmojiPresentation8renderer(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut i64, mut a3: *mut i64, mut a4: u64) -> [u8; 16]
{
  let mut v1: bool; // tmp
  let mut v2: *mut i64; // stack - 0x98 | stack - 0xc8 | x27 | x28
  let mut v3: *mut i64; // stack - 0x90 | stack - 0xc0 | x20 | x27
  let mut v4: *mut i64; // stack - 0x90 | x25
  let mut v5: *mut *const (); // pc
  let mut v6: *mut i64; // stack - 0xf0 | x19 | x3
  let mut v7: *mut i64; // d0 | stack - 0x90 | stack - 0xc8 | x25 | x28 | x9
  let mut v8: i64; // stack - 0x88 | x21 | x8
  let mut v9: i64; // stack - 0x80
  let mut v10: *mut i64; // stack - 0x98 | stack - 0xb8 | x26 | x27 | x8
  let mut v11: [u8; 16]; // q1 | stack - 0xe0
  let mut v12: i64; // x0 | x10 | x25 | x26 | x28 | x9
  let mut v13: *mut [u8; 16]; // x0 | x28
  let mut v14: i64; // x0 | x25
  let mut v15: *mut u64; // x0 | x19 | x26
  let mut v16: [u8; 16]; // x1:x0
  let mut v17: *mut u64; // x8
  let mut v18: *mut i64; // stack - 0xb0 | x22 | x26 | x8
  let mut v19: i64; // stack - 0x88 | x20 | x21 | x8
  let mut v20: *mut i64; // x9
  let mut v21: u64; // x9
  let mut v22: u64; // x21
  let mut v23: [u8; 16]; // d0 | q0
  let mut v24: u64; // stack - 0xe8 | x22 | x4
  let mut v25: u64; // stack - 0xd0 | x8
  let mut v26: *mut i64; // q0 | stack - 0x90 | stack - 0xc0 | x25 | x27
  let mut v27: *mut i64; // d1 | stack - 0x90 | stack - 0x98 | stack - 0xb8 | x0 | x26 | x8
  let mut v28: *mut i64; // q1 | stack - 0xb0 | x1 | x25 | x26
  let mut v29: [u8; 16]; // q0 | stack - 0xa8
  let mut v30: *mut i64; // stack - 0x90 | stack - 0xb8 | x0 | x20 | x25
  let mut v31: i64; // stack - 0x78
  let mut v32: *mut i64; // stack - 0x70 | stack - 0xc8 | x28
  let mut v33: i64; // stack - 0x68 | x8
  
  v6 = a3;
  v24 = a4;
  __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread15worktree_labels(&mut v7,a1);
  v19 = v27 as i64 * 0x78;
  if v27 <= (0x111111111111111 as *mut i64) {
    /* kuna: unstructured goto to label_1039611c4 */ panic!("kuna: unstructured goto to label_1039611c4");
  }
  v22 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v22,v19);
// label_1039611c4:
    v3 = v26;
    v2 = v7;
    if v19 == 0 {
      v10 = core::ptr::null_mut__;
      v30 = 0x8 as *mut i64;
      /* kuna: unstructured goto to label_1039611f4 */ panic!("kuna: unstructured goto to label_1039611f4");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v22 = 8;
    v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,8) as *mut i64;
    if !(v30 == core::ptr::null_mut__) {
      break;
    }
  }
  v10 = v27;
// label_1039611f4:
  v33 = v3 as i64 + v27 as i64 * 0x10;
  v7 = &mut v8;
  v8 = 0;
  v9 = v3 as i64;
  v31 = v3 as i64;
  v32 = v2;
  v26 = core::ptr::null_mut__;
  v27 = v30;
  v28 = a1;
  __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB1S_8adapters3map8map_foldBX_TBX_INtNtB1U_6option6OptionTNtNtB11_7history10WorktreeIdNtNtB11_5delta10TimelineIdNtB3T_14HistoryVersionEEEuNCNvMNtCs5yj3heXl1W2_12delta_common12custom_emojiNtB5e_23CustomEmojiPresentation8renderer0NCINvNvB1M_8for_each4callB3p_NCINvMsj_B8_INtB8_3VecB3p_E14extend_trustedINtB2S_3MapBI_B59_EE0E0E0EB5g_(&mut v9,&mut v7);
  v19 = v8;
  v3 = v30;
  v2 = v10;
  if (a0[2] != v8 || (v12 = a0[1], __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB9_6option6OptionTNtNtBH_7history10WorktreeIdNtNtBH_5delta10TimelineIdNtB1Q_14HistoryVersionEEEINtB5_14SlicePartialEqBC_E17equal_same_lengthCs5yj3heXl1W2_12delta_common(v12,v30,v8) & 1 == 0)) {
    __RNvNtCs5yj3heXl1W2_12delta_common12custom_emoji13custom_emojis(&mut v10,a1);
    v4 = v30;
    v18 = &mut v30[v8 * 8];
    __RINvXsd_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3setINtB6_8BTreeSetNtNtBc_6string6StringEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorB18_E9from_iterINtNtNtB1B_8adapters3map3MapINtNtNtB1D_5slice4iter4IterNtNtCs5yj3heXl1W2_12delta_common12custom_emoji11CustomEmojiENCNvMB3E_NtB3E_23CustomEmojiPresentation8renderers_0EEB3G_(v11,v30,v18);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
    if v13 != core::ptr::null_mut__ {
      v23._8_8_ = 1;
      v23._0_8_ = 1;
      *v13 = v23._0_16_;
      v13[1] = v11._0_16_;
      *(v13[2] as *mut u64) = v25;
      v20 = a0[3] as *mut i64;
      v12 = *v20 + -1;
      *v20 = v12;
      if v12 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtNtNtB7_11collections5btree3set8BTreeSetNtNtB7_6string6StringEE9drop_slowCs5yj3heXl1W2_12delta_common(&mut a0[3]);
      }
      a0[3] = v13 as i64;
      v12 = *a2;
      v7 = v4;
      v26 = v4;
      v27 = v10;
      v28 = v18;
      __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB4_9into_iter8IntoIterNtNtCs5yj3heXl1W2_12delta_common12custom_emoji11CustomEmojiENCNvMB2n_NtB2n_23CustomEmojiPresentation8renderers0_0ETNtNtB6_6string6StringNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtCsbDOmPPY3Dh7_4path8rel_path10RelPathBufEEB2p_(&mut v9,&mut v7);
      v14 = __RNvMs_NtCs8Xwf1g8Uyxg_8tools_ui13thread_assetsNtB4_12ThreadAssets23capture_worktree_images(v12 + 0x10,&mut v9);
      v18 = a0[4] as *mut i64;
      v12 = *v18 + -1;
      *v18 = v12;
      if v12 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtB7_6string6StringNtNtCs8Xwf1g8Uyxg_8tools_ui13thread_assets21CapturedWorktreeImageINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEE9drop_slowB1X_(&mut a0[4]);
      }
      a0[4] = v14;
      v12 = a0[2];
      if v12 != 0 {
        v15 = (a0[1] + 0x50) as *mut u64;
        loop {
          if (*(&mut v15[-7] as *mut u8) != 0x2 && (2 <= (v15[4] as u64))) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v15,v15[4] << 5,8);
          }
          v15 = &mut v15[0xf];
          v12 -= 1;
          if !(v12 != 0) {
            break;
          }
        }
      }
      if *a0 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[1],*a0 * 0x78,8);
      }
      *a0 = v2 as i64;
      a0[1] = v3 as i64;
      a0[2] = v19;
      v17 = a0[3] as *mut u64;
      if v17[4] == 0 {
        /* kuna: unstructured goto to label_1039614d4 */ panic!("kuna: unstructured goto to label_1039614d4");
      }
      v1 = 0;
      /* kuna: unstructured goto to label_1039613a8 */ panic!("kuna: unstructured goto to label_1039613a8");
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  }
  else {
    v17 = a0[3] as *mut u64;
    if v17[4] == 0 {
      if v19 != 0 {
        v18 = &mut v3[10];
        loop {
          if (*(&mut v18[-7] as *mut u8) != 0x2 && (2 <= (v18[4] as u64))) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v18,v18[4] << 5,8);
          }
          v18 = &mut v18[0xf];
          v19 -= 1;
          if !(v19 != 0) {
            break;
          }
        }
      }
      if v2 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2 as i64 * 0x78,8);
      }
// label_1039614d4:
      v19 = *a3;
      *a3 = v19 + -1;
      if v19 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(&mut v6);
      }
      v15 = core::ptr::null_mut__;
      v16._8_8_ = 0x109755018; // return-dupe
      v16._0_8_ = v15 as u64;
      return v16._0_16_;
    }
    v1 = 1;
// label_1039613a8:
    v21 = *v17;
    *v17 = v21 + 1;
    if 0xffffffffffffffff <= v21 {
      v5 = SoftwareBreakpoint(1,0x103961538) as *mut *const (); // jump-as-call, return-dupe
      return (*v5)();
    }
    v12 = a0[3];
    __RNvMs_NtCs8Xwf1g8Uyxg_8tools_ui13thread_assetsNtB4_12ThreadAssets23worktree_image_renderer(&mut v7,a2,&mut a0[4],a3,a4);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
    if v15 != core::ptr::null_mut__ {
      *v15 = 1;
      v15[1] = 1;
      v15[2] = v12;
      v15[3] = v7 as u64;
      v15[4] = v26 as u64;
      v15[5] = v27 as u64;
      v15[6] = v28 as u64;
      *(&mut v15[7] as *mut [u8; 16]) = v29._0_16_;
      if v1 {
        if v19 != 0 {
          v18 = &mut v3[10];
          loop {
            if (*(&mut v18[-7] as *mut u8) != 0x2 && (2 <= (v18[4] as u64))) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v18,v18[4] << 5,8);
            }
            v18 = &mut v18[0xf];
            v19 -= 1;
            if !(v19 != 0) {
              break;
            }
          }
        }
        if v2 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2 as i64 * 0x78,8);
        }
      }
      v16._8_8_ = 0x109755018;
      v16._0_8_ = v15 as u64;
      return v16._0_16_;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
  v5 = SoftwareBreakpoint(1,0x103961538) as *mut *const ();
  return (*v5)();
}
