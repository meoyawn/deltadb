// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::render_prompt_structure_breakdown
// Address: 0x102600f00; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view33render_prompt_structure_breakdown(mut a0: u64, mut a1: *mut (), mut a2: *mut i64, mut a3: *mut (), mut a4: u64) // return-dupe
{
  let mut v1: i32; // w26 | w27
  let mut v2: i32; // w23 | w27
  let mut v3: i64; // stack - 0x1148 | stack - 0xa8 | x8 | x9
  let mut v4: i64; // stack - 0x90 | x0 | x8
  let mut v5: *mut u8; // d0 | stack - 0x610 | stack - 0x630 | x11 | x8
  let mut v6: [u8; 17]; // stack - 0x71
  let mut v7: i64; // stack - 0xf0 | stack - 0xf8 | x21 | x25 | x8
  let mut v8: [u8; 8]; // stack - 0x2b8 | w8
  let mut v9: [u8; 1016]; // stack - 0xb60
  let mut v10: *mut i64; // stack - 0x1128 | x1 | x8
  let mut v11: [u8; 192]; // stack - 0x1120
  let mut v12: [u8; 24]; // stack - 0xb80
  let mut v13: i64; // stack - 0xf0 | tmp_ldxn | x25 | x8
  let mut v14: i64; // stack - 0xf8 | x0 | x21 | x8 | x9
  let mut v15: *mut i32; // x8
  let mut v16: *mut [u8; 16]; // x8
  let mut v17: *mut [u8; 16]; // stack - 0x1130 | stack - 0x88 | x8 | x9
  let mut v18: u64; // stack - 0x80 | x10 | x26
  let mut v19: i64; // stack - 0xe8 | x24
  let mut v20: *mut i32; // stack - 0xa0 | x19 | x25
  let mut v21: [u8; 16]; // q0
  let mut v22: u64; // d1
  let mut v23: u64; // q1
  let mut v24: u64; // stack - 0x1060
  let mut v25: u32; // stack - 0xbe0
  let mut v26: u32; // stack - 0xba0
  let mut v27: u8; // stack - 0xb68
  let mut v28: i64; // stack - 0x768 | x8
  let mut v29: u64; // q0 | stack - 0x628
  let mut v30: [u8; 16]; // q0 | stack - 0x620
  let mut v31: *mut u8; // stack - 0x610 | stack - 0x630 | x11
  let mut v32: u64; // stack - 0x608
  let mut v33: i64; // stack - 0x600 | stack - 0x620 | x8
  let mut v34: u64; // stack - 0x5f8 | stack - 0x618 | x9
  let mut v35: u64; // stack - 0x5f0 | x10
  let mut v36: u8; // stack - 0x2b0
  let mut v37: *mut u8; // stack - 0x2a8
  let mut v38: u64; // stack - 0x2a0
  let mut v39: i64; // stack - 0xf0 | x25 | x8
  let mut v40: i64; // stack - 0xe8 | stack - 0xf8 | x21 | x24 | x8
  let mut v41: i64; // stack - 0xe0 | x8
  let mut v42: u64; // stack - 0xd8
  let mut v43: *mut i64; // stack - 0xd0 | x8
  let mut v44: *mut *mut i64; // stack - 0xc8 | x8
  let mut v45: *mut (); // stack - 0x1138 | stack - 0xc0 | x19 | x2 | x20
  let mut v46: u64; // stack - 0x1150 | stack - 0xb8 | x21 | x3 | x9
  let mut v47: *mut u8; // stack - 0xb0 | x8
  let mut v48: *mut i32; // stack - 0xa0 | x19 | x25
  let mut v49: i64; // stack - 0x98 | x8
  let mut v50: *mut [u8; 16]; // stack - 0x1130 | stack - 0x88 | x8 | x9
  let mut v51: u64; // stack - 0x80 | x10 | x26
  
  v24 = 0;
  v10 = a2; // branch-flip
  if a1 != core::ptr::null_mut__ {
    __RNvCs8IpwkmZUuEM_11thread_view27prompt_structure_components(&mut v3,a1);
    v33 = *(*((a1 as i64 + 0x28) as *mut [u8; 16]) as *mut i64);
    v34 = *((a1 as i64 + 0x30) as *mut u64);
    v30._0_16_ = *((a1 as i64 + 0x28) as *mut [u8; 16]);
    v35 = *((a1 as i64 + 0x38) as *mut u64);
    if v33 == 0 {
      v35 = 0;
    }
    v5 = ((v33 != 0) as u64) as *mut u8;
    v29 = 0;
    v32 = 0;
    v31 = v5;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2o_6filter6FilterINtNtNtNtB6_11collections5btree3map4IterNtNtB6_6string6StringyENCNvB13_21prompt_structure_rows0ENCB4x_s_0EE9from_iterB13_(&mut v4,&mut v5);
    v5 = v6;
    if 2 <= v51 {
      if 0x15 <= v51 { // branch-flip
        __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtNtB8_3cmp7ReverseyENCNvB11_21prompt_structure_rowss0_0E0INtNtB1U_3vec3VecBZ_EEB11_(v50,v51,&mut v5);
      }
      else {
        __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtNtBa_3cmp7ReverseyENCNvB1o_21prompt_structure_rowss0_0E0EB1o_(v50,v51,1,&mut v5);
      }
    }
    v7 = 0;
    v39 = 8;
    v40 = 0;
    if v49 != 0 { // branch-flip
      if v51 != 0 { // branch-flip
        v19 = 0;
        v20 = v48;
        loop {
          v1 = *v20;
          if v1 == 2 {
            break;
          }
          v2 = v20[1];
          v5 = *(&mut v20[2] as *mut *mut u8);
          v29 = *(&mut v20[4] as *mut u64);
          v30._0_16_ = *(&mut v20[6] as *mut [u8; 16]);
          if v19 == v7 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowE8grow_oneBO_(&mut v7);
          }
          v15 = (v39 + v19 * 0x28) as *mut i32;
          *v15 = v1;
          v15[1] = v2;
          *(&mut v15[2] as *mut *mut u8) = v5;
          *(&mut v15[4] as *mut u64) = v29;
          *(&mut v15[6] as *mut [u8; 16]) = v30._0_16_;
          v40 = v19 + 1;
          v19 = v40;
          if (v1 == 1 && (v2 == 4)) {
            if ((v7 - v40) as u64) < v51 {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v7,v40,v51,8,0x28);
            }
            v16 = (v39 + v40 * 0x28) as *mut [u8; 16];
            v19 = v51 + v40;
            v17 = v50;
            v18 = v51;
            loop {
              v21 = *v17;
              v22 = *(v17[1] as *mut u64);
              v23 = *(&mut v17[1][8] as *mut u64);
              *(v16[2] as *mut u64) = *(v17[2] as *mut u64);
              *v16 = v21;
              *(v16[1] as *mut u64) = v22;
              *(&mut v16[1][8] as *mut u64) = v23;
              v16 = &mut v16[2][8] as *mut [u8; 16];
              v17 = &mut v17[2][8] as *mut [u8; 16];
              v18 -= 1;
              if !(v18 != 0) {
                break;
              }
            }
            v40 = v19;
          }
          v20 = &mut v20[10];
          if !(v20 != &mut v48[v49 * 10]) {
            break;
          }
        }
      }
      else {
        v19 = 0;
        loop {
          v20 = &mut v48[v19 * 10];
          v1 = *v20;
          if v1 == 2 {
            break;
          }
          v2 = v20[1];
          v5 = *(&mut v20[2] as *mut *mut u8);
          v29 = *(&mut v20[4] as *mut u64);
          v30._0_16_ = *(&mut v20[6] as *mut [u8; 16]);
          if v19 == v7 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowE8grow_oneBO_(&mut v7);
          }
          v15 = (v39 + v19 * 0x28) as *mut i32;
          *v15 = v1;
          v15[1] = v2;
          *(&mut v15[2] as *mut *mut u8) = v5;
          *(&mut v15[4] as *mut u64) = v29;
          *(&mut v15[6] as *mut [u8; 16]) = v30._0_16_;
          v19 += 1;
          v40 = v19;
          if !(&mut v20[10] != &mut v48[v49 * 10]) {
            break;
          }
        }
      }
    }
    else {
      v19 = 0;
    }
    if v3 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v3 * 0x28,8);
      v19 = v40;
    }
    v13 = v39;
    v14 = v7;
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v4 * 0x28,8);
    }
    if v19 != 0 {
      v4 = __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown11total_bytes(a1);
      __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(&mut v5,0x109636788);
      if v8[0] != 0xff {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs8IpwkmZUuEM_11thread_view(v8);
      }
      v8[0] = 0x2;
      v36 = 0x18;
      v37 = _prompt_structure_rows_;
      v38 = 0x15;
      memcpy(v9,&mut v5,0x530);
      *((v28 + 0x1e8) as *mut u64) = 0x3f80000000000002;
      *((v28 + 0x1b8) as *mut u64) = 0x3ec0000000000001;
      *((v28 + 0x1c0) as *mut u64) = 0x3ec0000000000001;
      *((v28 + 0x210) as *mut u64) = 0x41a0000000000001;
      *((v28 + 0x271) as *mut u8) = 3;
      v41 = v13 + v19 * 0x28;
      v7 = v13;
      v40 = v14;
      v43 = &mut v4;
      v42 = 0;
      v44 = &mut v10;
      v47 = v6;
      v39 = v13;
      v45 = a3;
      v46 = a4;
      __RINvYINtNtNtCsknDSj2gI8Pz_4gpui8elements3div8StatefulNtB6_3DivENtNtBa_7element13ParentElement8childrenB3_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1K_9enumerate9EnumerateINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowEENCNvB3M_33render_prompt_structure_breakdowns_0EEB3M_(&mut v5,v9,&mut v7);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements3div8StatefulNtBX_3DivEECs8IpwkmZUuEM_11thread_view(a0,&mut v5);
      v14 = *((a3 as i64 + 8) as *mut i64);
      /* kuna: unstructured goto to label_102601278 */ panic!("kuna: unstructured goto to label_102601278");
    }
  }
  else {
    v14 = 0;
    v13 = 8;
  }
  __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v11);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v12,_No_prompt_data_availableprompt_structure_rows_,0x18);
  v27 = 0;
  v25 = 2;
  v26 = 0xe;
  __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(a0,v11,0x109636770);
  if v14 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v14 * 0x28,8);
  }
  v14 = *((a3 as i64 + 8) as *mut i64);
// label_102601278:
  if v14 != -1 {
    v13 = *((v14 + 8) as *mut i64);
    *((v14 + 8) as *mut i64) = v13 + -1;
    LORelease();
    if v13 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,0x50,8);
    }
  }
  v14 = *v10;
  *v10 = v14 + -1;
  if v14 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell4CellINtNtBI_6option6OptionTjNtCs8IpwkmZUuEM_11thread_view20PromptStructureColorEEEE9drop_slowB1B_(&mut v10);
    return;
  }
  return;
}
