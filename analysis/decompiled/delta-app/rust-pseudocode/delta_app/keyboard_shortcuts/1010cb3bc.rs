// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::keyboard_shortcuts::render_shortcut_row
// Address: 0x1010cb3bc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app18keyboard_shortcuts19render_shortcut_row(mut a0: *mut i64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64, mut a6: u64) // return-dupe x3
{
  let mut v1: u32; // w8
  let mut v2: u64; // stack - 0x2198 | x27
  let mut v3: i32; // tmp
  let mut v4: i64; // stack - 0x2168 | x8
  let mut v5: i64; // d0 | stack - 0x2118 | stack - 0xba0 | x9
  let mut v6: [u8; 24]; // stack - 0x2108
  let mut v7: *mut i64; // d0 | ram 0x10956fc90 | stack - 0x2150 | x21 | x22 | x9
  let mut v8: [u8; 144]; // stack - 0x20f0
  let mut v9: [u8; 24]; // stack - 0x1b50
  let mut v10: [u8; 16]; // q0 | stack - 0x1600 | stack - 0x98 | x8
  let mut v11: *mut i64; // stack - 0x2120 | x8
  let mut v12: [u8; 16]; // q0 | stack - 0x98
  let mut v13: [u8; 120]; // stack - 0xb70
  let mut v14: *mut i64; // stack - 0x2120 | stack - 0xb90 | x8
  let mut v15: [*mut i64; 159]; // stack - 0xaf8 | x8
  let mut v16: *mut i64; // stack - 0x1b30 | stack - 0x2160 | x19 | x21
  let mut v17: [u8; 112]; // stack - 0x10d0
  let mut v18: [u8; 24]; // stack - 0x600
  let mut v19: [u8; 104]; // stack - 0x1138
  let mut v20: [u8; 1016]; // stack - 0x5e0
  let mut v21: [u8; 104]; // stack - 0x118
  let mut v22: [u8; 104]; // stack - 0x1668
  let mut v23: *mut struct_12; // x0 | x21
  let mut v24: *mut u64; // stack - 0x15f8 | stack - 0xb78 | x0 | x19 | x26
  let mut v25: u64; // stack - 0x15f0 | x1 | x24 | x26 | x28 | x8
  let mut v26: *mut [u8; 16]; // x8 | x9
  let mut v27: i64; // q0 | stack - 0x1600 | stack - 0x2148 | x19 | x8
  let mut v28: i64; // d0 | q1 | stack - 0x2138 | tmp_ldxn | x0 | x1 | x20 | x25 | x8 | x9
  let mut v29: *mut i64; // stack - 0x1b28 | stack - 0x2150 | stack - 0x21a0 | x10 | x19 | x21 | x22 | x8
  let mut v30: u64; // x19
  let mut v31: bool; // w20
  let mut v32: *mut i64; // stack - 0x1b28 | stack - 0x2110 | stack - 0x2160 | x19 | x20 | x21 | x22 | x9
  let mut v33: *mut i64; // stack - 0x1b28 | stack - 0x2160 | x19 | x21
  let mut v34: *mut u64; // x22
  let mut v35: *mut i64; // stack - 0x2160 | x19 | x21 | x22
  let mut v36: *mut (); // x0 | x24
  let mut v37: u64; // stack - 0x15f0 | x1 | x26 | x28
  let mut v38: u64; // d0 | stack - 0xb80 | x20
  let mut v39: i64; // d0 | q1
  let mut v40: [u8; 16]; // q0 | x1:x0
  let mut v41: u64; // q0
  let mut v42: u64; // d1 | q1
  let mut v43: [u8; 16]; // q1 | x1:x0
  let mut v44: u64; // d2 | q1
  let mut v45: u64; // q2
  let mut v46: u64; // d3
  let mut v47: [u8; 16]; // q3
  let mut v48: u64; // q3
  let mut v49: u64; // stack - 0x2198 | x27
  let mut v50: *mut i64; // stack - 0x2160 | x0 | x19 | x21
  let mut v51: u64; // stack - 0x2158 | x20
  let mut v52: i64; // q0 | ram 0x10956fc98 | stack - 0x2148 | x19
  let mut v53: u64; // d1 | ram 0x10956fca0 | stack - 0x2140
  let mut v54: i64; // q1 | ram 0x10956fca8 | stack - 0x2138 | x20
  let mut v55: i64; // stack - 0x2130 | x0 | x8
  let mut v56: i64; // stack - 0x2128 | x1
  let mut v57: i64; // stack - 0x2118 | x8 | x9
  let mut v58: *mut i64; // stack - 0x2110 | x10 | x19 | x8
  let mut v59: u64; // stack - 0x2060
  let mut v60: u32; // stack - 0x1bb0
  let mut v61: u32; // stack - 0x1b70
  let mut v62: u8; // stack - 0x1b38
  let mut v63: *mut i64; // stack - 0x1b28 | x19 | x21
  let mut v64: i64; // stack - 0x1b20 | stack - 0x2168 | x8
  let mut v65: *mut i64; // stack - 0x1b18 | stack - 0x2190 | x27
  let mut v66: u64; // stack - 0x15f0 | stack - 0x88 | x1 | x11 | x26 | x28 | x9
  let mut v67: u8; // stack - 0x15d0
  let mut v68: u32; // stack - 0x15c8
  let mut v69: u32; // stack - 0x15b4
  let mut v70: u64; // stack - 0x1060
  let mut v71: i64; // stack - 0xcd8 | x19
  let mut v72: i64; // q0 | stack - 0x2118 | stack - 0xb98 | w8 | x9
  let mut v73: i64; // stack - 0xb88 | x10
  let mut v74: u64; // stack - 0xb80 | x20
  let mut v75: *mut u64; // stack - 0xb78 | x19
  let mut v76: u8; // stack - 0x5e8
  let mut v77: i64; // stack - 0x1e8 | x8
  let mut v78: u64; // d0 | d1 | stack - 0x15f8 | stack - 0x80 | stack - 0xb0
  let mut v79: u64; // q0 | q1 | stack - 0x15f0 | stack - 0x78 | stack - 0xa8
  let mut v80: u64; // stack - 0x88 | x11 | x9
  let mut v81: u64; // d0 | d1 | stack - 0x15f8 | stack - 0x80
  let mut v82: u64; // q0 | q1 | stack - 0x15f0 | stack - 0x78
  
  v70 = 0;
  v59 = 0;
  __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window19bindings_for_action(&mut v4,a5,a3,a4);
  v29 = a0; // branch-flip
  if v51 != 0 {
    v35 = v50;
    v25 = v51 >> 1;
    if v25 != 0 {
      v32 = &mut v50[v51 * 0x16 + -10];
      v29 = &mut v50[10];
      loop {
        v28 = v29[-10];
        v27 = v29[-9];
        v39 = v32[-0xb];
        v29[-10] = v32[-0xc];
        v29[-9] = v39;
        v32[-0xc] = v28;
        v32[-0xb] = v27;
        v28 = v29[-8];
        v27 = v29[-7];
        v39 = v32[-9];
        v29[-8] = v32[-10];
        v29[-7] = v39;
        v32[-10] = v28;
        v32[-9] = v27;
        v28 = v29[-6];
        v27 = v29[-5];
        v39 = v32[-7];
        v29[-6] = v32[-8];
        v29[-5] = v39;
        v32[-8] = v28;
        v32[-7] = v27;
        v28 = v29[-4];
        v27 = v29[-3];
        v39 = v32[-5];
        v29[-4] = v32[-6];
        v29[-3] = v39;
        v32[-6] = v28;
        v32[-5] = v27;
        v28 = v29[-2];
        v27 = v29[-1];
        v39 = v32[-3];
        v29[-2] = v32[-4];
        v29[-1] = v39;
        v32[-4] = v28;
        v32[-3] = v27;
        v28 = *v29;
        v27 = v29[1];
        v39 = v32[-1];
        *v29 = v32[-2];
        v29[1] = v39;
        v32[-2] = v28;
        v32[-1] = v27;
        v28 = v29[2];
        v27 = v29[3];
        v39 = v32[1];
        v29[2] = *v32;
        v29[3] = v39;
        *v32 = v28;
        v32[1] = v27;
        v28 = v29[4];
        v27 = v29[5];
        v39 = v32[3];
        v29[4] = v32[2];
        v29[5] = v39;
        v32[2] = v28;
        v32[3] = v27;
        v28 = v29[6];
        v27 = v29[7];
        v39 = v32[5];
        v29[6] = v32[4];
        v29[7] = v39;
        v32[4] = v28;
        v32[5] = v27;
        v28 = v29[8];
        v27 = v29[9];
        v39 = v32[7];
        v29[8] = v32[6];
        v29[9] = v39;
        v32[6] = v28;
        v32[7] = v27;
        v40 = *(&mut v29[10] as *mut [u8; 16]);
        v28 = v32[9];
        v29[10] = v32[8];
        v29[0xb] = v28;
        *(&mut v32[8] as *mut [u8; 16]) = v40;
        v32 = &mut v32[-0x16];
        v29 = &mut v29[0x16];
        v25 -= 1;
        if !(v25 != 0) {
          break;
        }
      }
    }
    v23 = (*dat_1099fcff8)() as *mut struct_12;
    if (*v23).field_0x10 != 0x1 { // branch-flip
      v40 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v56 = SUB168(v40,8);
      v55 = SUB168(v40,0);
      (*v23).field_0x8 = v56;
      (*v23).field_0x10 = 1;
    }
    else {
      v55 = (*v23).field_0x0;
      v56 = (*v23).field_0x8;
    }
    (*v23).field_0x0 = v55 + 1;
    v7 = dat_10956fc90;
    v52 = dat_10956fc98;
    v53 = dat_10956fca0;
    v54 = dat_10956fca8;
    v11 = core::ptr::null_mut__;
    v57 = 8;
    v58 = core::ptr::null_mut__;
    v16 = v35;
    v64 = v4;
    v34 = (&mut v5 as u64 | 4) as *mut u64;
    v32 = v35;
    v33 = v35;
    v65 = &mut v35[v51 * 0x16];
    loop {
      v29 = &mut v33[0x16];
      v63 = v29;
      if *(v33 as *mut i32) == 2 {
        break;
      }
      v5 = CONCAT44(v5._4_4_,*(v33 as *mut i32));
      v38 = *((v32 as i64 + 0x24) as *mut u64);
      v41 = *((v32 as i64 + 0x2c) as *mut u64);
      v42 = *((v32 as i64 + 0x14) as *mut u64);
      v44 = *((v32 as i64 + 0x1c) as *mut u64);
      v45 = *((v32 as i64 + 0xc) as *mut u64);
      *v34 = *((v32 as i64 + 4) as *mut u64);
      v34[1] = v45;
      v34[2] = v42;
      v34[3] = v44;
      v34[4] = v38;
      v34[5] = v41;
      v38 = *((v32 as i64 + 0x44) as *mut u64);
      v41 = *((v32 as i64 + 0x4c) as *mut u64);
      v42 = *((v32 as i64 + 0x5c) as *mut u64);
      v44 = *((v32 as i64 + 100) as *mut u64);
      v45 = *((v32 as i64 + 0x6c) as *mut u64);
      v46 = *((v32 as i64 + 0x34) as *mut u64);
      v48 = *((v32 as i64 + 0x3c) as *mut u64);
      v34[10] = *((v32 as i64 + 0x54) as *mut u64);
      v34[0xb] = v42;
      v34[0xc] = v44;
      v34[0xd] = v45;
      v34[6] = v46;
      v34[7] = v48;
      v34[8] = v38;
      v34[9] = v41;
      v40 = *((v32 as i64 + 0x84) as *mut [u8; 16]);
      v43 = *((v32 as i64 + 0x94) as *mut [u8; 16]);
      v47 = *((v32 as i64 + 0x74) as *mut [u8; 16]);
      *((v34 as i64 + 0x9c) as *mut [u8; 16]) = *(&mut v32[0x14] as *mut [u8; 16]);
      *(&mut v34[0x10] as *mut [u8; 16]) = v40;
      *(&mut v34[0x12] as *mut [u8; 16]) = v43;
      *(&mut v34[0xe] as *mut [u8; 16]) = v47;
      v40 = __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding10keystrokes(&mut v5);
      __RNvNtNtCsEUXNfmgVVH_2ui10components10keybinding19text_for_keystrokes(v6,SUB168(v40,0),SUB168(v40,8),a6);
      if __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCs8hsSsqM5tuH_9delta_app(&mut v7,v6) & 1 == 0 {
        if v58 != core::ptr::null_mut__ {
          __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v8);
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v9,0x107bbe98d,2);
          v62 = 0;
          v60 = 2;
          v61 = 0xe;
          __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v10,v8,s_10957d0c0);
          v32 = v58;
          if v58 == v11 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v11);
          }
          v26 = (v57 + v32 as i64 * 0x18) as *mut [u8; 16];
          *v26 = v10._0_16_;
          *(v26[1] as *mut u64) = v66;
          v58 = (v32 as i64 + 1) as *mut i64;
        }
        v40 = __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding10keystrokes(&mut v5);
        v25 = SUB168(v40,8);
        v28 = SUB168(v40,0);
        if 0x249249249249249 < v25 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v36);
          /* kuna: unstructured goto to label_1010cb958 */ panic!("kuna: unstructured goto to label_1010cb958");
        }
        v2 = v25 * 0x38;
        if v2 != 0 { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v2,8) as *mut ();
          if v36 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v2); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          if v25 != 0 { // branch-flip
            v30 = 0;
            v37 = v25;
            loop {
              if v2 == v30 {
                break;
              }
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,v28 + v30);
              v32 = (v28 + v30 + 0x18) as *mut i64;
              v27 = *v32;
              if v27 != -1 {
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,v32);
                v81 = v10._8_8_;
                v82 = v66;
                v27 = v10._0_8_;
              }
              v26 = (v36 as i64 + v30) as *mut [u8; 16];
              v10._0_16_ = v12._0_16_;
              v66 = v80;
              v78 = v81;
              v79 = v82;
              *v26 = v12._0_16_;
              *(v26[1] as *mut u64) = v80;
              *(&mut v26[1][8] as *mut i64) = v27;
              *(v26[2] as *mut u64) = v81;
              *(&mut v26[2][8] as *mut u64) = v82;
              v1 = *((v28 + v30 + 0x30) as *mut u32);
              v26[3][4] = *((v28 + v30 + 0x34) as *mut u8);
              *(v26[3] as *mut u32) = v1;
              v30 += 0x38;
              v37 -= 1;
              if !(v37 != 0) {
                break;
              }
            }
            v31 = 0;
            v49 = v2;
          }
          else {
            v49 = 0;
            v31 = 1;
          }
        }
        else {
          v49 = 0;
          v31 = 1;
          v36 = 0x8 as *mut ();
        }
        v40 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v2);
        v43 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v2);
        v24 = SUB168(v43,0);
        if SUB168(v43,8) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v24 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(SUB168(v43,8),v24) as *mut u64;
        }
        if v24 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(SUB168(v40,0),SUB168(v40,8));
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v2);
        }
        *v24 = 1;
        v24[1] = 1;
        memcpy(&mut v24[2],v36,v2);
        if !v31 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v49,8);
        }
        v10._8_8_ = v24 as u64;
        v67 = 0xff;
        v10._0_4_ = 2;
        v68 = 0xffffffff;
        v69 = 0;
        v66 = v25;
        __RNvXse_NtNtCsEUXNfmgVVH_2ui10components10keybindingNtB5_10KeyBindingNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v12,v10,s_10957d0d8);
        v32 = v58;
        if v58 == v11 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v11);
        }
        v26 = (v57 + v32 as i64 * 0x18) as *mut [u8; 16];
        *v26 = v12._0_16_;
        *(v26[1] as *mut u64) = v80;
        v58 = (v32 as i64 + 1) as *mut i64;
      }
      v24 = v75;
      v38 = v74;
      if *v75 as *mut *const () != core::ptr::null_mut__ {
        (*(*v75 as *mut *const ()))(v74);
      }
      if v24[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v24[1],v24[2]);
      }
      __RNvXsz_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtNtCsknDSj2gI8Pz_4gpui8platform9keystroke19KeybindingKeystrokej2_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v13);
      if (v15[0] != core::ptr::null_mut__ && (v28 = *v15[0], *v15[0] = v28 + -1, v28 + -1 == 0)) {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtNtCsknDSj2gI8Pz_4gpui6keymap7context26KeyBindingContextPredicateE9drop_slowBJ_(v15);
      }
      else {
      }
      if v72 as u8 != 0xff {
        if 0x19 <= (v72 as u8) {
          v28 = *v14;
          *v14 = v28 + -1;
          LORelease();
          if v28 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v14);
          }
        }
      }
      v32 = v29;
      v33 = v29;
      if !(v29 != &mut v35[v51 * 0x16]) {
        break;
      }
    }
    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCsknDSj2gI8Pz_4gpui6keymap7binding10KeyBindingENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v16);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v17,s_10957d090);
    *((v71 + 0x198) as *mut u64) = 0x3ec0000000000001;
    *((v71 + 0x1a8) as *mut u64) = 0x3ec0000000000001;
    *((v71 + 0x1e8) as *mut u64) = 0x3f80000000000002;
    *((v71 + 0x27c) as *mut u8) = 6;
    *((v71 + 0x120) as *mut u64) = 0x3f80000000000000;
    v28 = *(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a6) as *mut i64);
    v5 = *((v28 + 0x35c) as *mut i64);
    v72 = *((v28 + 0x364) as *mut u64);
    *((v71 + 0x250) as *mut u32) = 1;
    *((v71 + 0x254) as *mut i64) = v5;
    *((v71 + 0x25c) as *mut i64) = v72;
    memcpy(v10,v17,0x530);
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v5);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v18,a1,a2);
    v76 = 0;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v16,&mut v5,0x1095112a8);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v19,&mut v16);
    memcpy(&mut v16,v10,0x530);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v20,s_10957d0a8);
    *((v77 + 0x1b8) as *mut u64) = 0x3e80000000000001;
    *((v77 + 0x1c0) as *mut u64) = 0x3e80000000000001;
    v73 = v57 + v58 as i64 * 0x18;
    v5 = v57;
    v72 = v57;
    v14 = v11;
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterB1k_ENCINvYINtNtNtB1o_8elements3div8StatefulNtB4J_3DivENtB1m_13ParentElement8childrenB1k_INtB3M_3VecB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v21,&mut v5);
    memcpy(&mut v5,v20,0x530);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v10,&mut v5);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v22,v10);
    memcpy(v10,&mut v16,0x530);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(a0,v10);
    v27 = v52;
    if v52 == 0 {
      return;
    }
    if v54 != 0 {
      v35 = &mut v7[1];
      v28 = *v7;
      v25 = CONCAT17(-(0 <= v28),CONCAT16(-(b'\0' <= (((v28 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v28 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v28 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v28 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v28 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v28 as u64) >> 8) as u8)),-(b'\0' <= (v28 as u8))))))))) & 0x8080808080808080;
      v29 = v7;
      v28 = v54;
      loop {
        while v25 == 0 {
          v32 = &mut v35[1];
          v39 = *v35;
          v29 = &mut v29[-0x18];
          v25 = CONCAT17(-(0 <= v39),CONCAT16(-(b'\0' <= (((v39 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v39 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v39 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v39 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v39 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v39 as u64) >> 8) as u8)),-(b'\0' <= (v39 as u8))))))))) & 0x8080808080808080;
          v35 = v32;
        }
        v2 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
        v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
        v3 = ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) as i32;
        if v29[-v3 as i64 * 3 + -3] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29[-v3 as i64 * 3 + -2],v29[-v3 as i64 * 3 + -3],1);
        }
        v25 = v25 - 1 & v25;
        v28 -= 1;
        if !(v28 != 0) {
          break;
        }
      }
    }
    v28 = v27 * 0x19 + 0x21;
    if v28 == 0 {
      return;
    }
    v50 = &mut v7[v27 * -3 + -3];
  }
  else {
// label_1010cb958:
    *v29 = 0;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsknDSj2gI8Pz_4gpui6keymap7binding10KeyBindingENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v4);
    if v4 == 0 {
      return;
    }
    v28 = v4 * 0xb0;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v28,8);
  return;
}
