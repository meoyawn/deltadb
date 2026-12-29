// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_profiles::legacy::parse_profile_file
// Address: 0x104af6368; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshTRkAf01xzq_14agent_profiles6legacy18parse_profile_file(mut a0: *mut struct_17, mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x80
  let mut v2: u8; // stack - 0x238 | w24
  let mut v3: u64; // q0 | stack - 0x128 | stack - 0x2a8 | x22 | x25
  let mut v4: *mut (); // d1 | stack - 0x120 | stack - 0x2a0 | x26 | x9
  let mut v5: u64; // d0 | q0 | stack - 0x110 | stack - 0x290 | x24 | x28
  let mut v6: u64; // d0 | stack - 0x100 | stack - 0x108 | stack - 0x280 | stack - 0x2d0 | x21 | x24 | x8
  let mut v7: u64; // q0 | stack - 0x278 | stack - 0xf0 | stack - 0xf8 | x23 | x27 | x28
  let mut v8: u64; // d1 | stack - 0x270 | stack - 0xf0 | x27 | x28 | x8
  let mut v9: u64; // d0 | q1 | stack - 0x268 | stack - 0xe8 | x1 | x20
  let mut v10: u64; // d0 | q0 | stack - 0x260 | stack - 0xe0 | x0
  let mut v11: u64; // q0 | stack - 0x258 | stack - 0xd8 | x1 | x9
  let mut v12: u64; // stack - 0x128 | stack - 0x148 | x11 | x22 | x23 | x8 | x9
  let mut v13: *mut u64; // d0 | stack - 0x250 | stack - 0xd0 | x10 | x9
  let mut v14: [u8; 24]; // stack - 0x190
  let mut v15: [u8; 8]; // stack - 0x220
  let mut v16: *mut u64; // stack - 0x118 | stack - 0x138 | stack - 0x2b8 | x0 | x20 | x8
  let mut v17: *mut (); // x0 | x22
  let mut v18: u64; // d0 | stack - 0x100 | stack - 0x130 | stack - 0x2b0 | x21 | x24
  let mut v19: *mut u64; // d0 | q1 | stack - 0x118 | stack - 0x298 | x1 | x20 | x23
  let mut v20: u64; // d0 | stack - 0x130 | stack - 0x148 | stack - 0x1a8 | stack - 0x220 | stack - 0x2c8 | stack - 0xf8 | x23
  let mut v21: u64; // q0 | stack - 0x140 | stack - 0x2c0 | x25 | x27
  let mut v22: u64; // q0 | stack - 0x248 | stack - 0xc8 | x10 | x9
  let mut v23: u64; // d0 | stack - 0x240 | stack - 0xc0 | x8
  let mut v24: u64; // q0 | stack - 0x238 | stack - 0xb8 | w24
  let mut v25: u64; // d0 | stack - 0x140 | stack - 0x230
  let mut v26: *mut u64; // q0 | stack - 0x138 | stack - 0x228
  let mut v27: u64; // q0 | stack - 0x140 | stack - 0x218 | stack - 0x2c0 | x25
  let mut v28: *mut u64; // stack - 0x138 | stack - 0x210 | stack - 0x2b8 | x8
  let mut v29: u64; // d0 | stack - 0x130 | stack - 0x208 | stack - 0x2b0 | x24
  let mut v30: i64; // q0 | stack - 0x128 | stack - 0x200 | stack - 0x2a8 | x22 | x25
  let mut v31: *mut (); // d1 | stack - 0x120 | stack - 0x1f8 | stack - 0x2a0 | x26 | x9
  let mut v32: *mut u64; // d0 | q1 | stack - 0x118 | stack - 0x1f0 | stack - 0x298 | x1 | x20
  let mut v33: u64; // d0 | q0 | stack - 0x110 | stack - 0x1e8 | stack - 0x290 | x24 | x28
  let mut v34: i64; // q0 | stack - 0x108 | stack - 0x1e0 | stack - 0x288 | stack - 0x2d0 | x24 | x8 | x9
  let mut v35: u64; // d1 | stack - 0x1c8 | stack - 0x270 | stack - 0xf0 | x27 | x28 | x8
  let mut v36: u64; // stack - 0x148 | stack - 0x1c0 | x22
  let mut v37: u64; // d0 | stack - 0x1b8 | stack - 0x230
  let mut v38: *mut u64; // q0 | stack - 0x1b0 | stack - 0x228
  let mut v39: u64; // stack - 0x130 | stack - 0x1a8 | x23
  let mut v40: u8; // stack - 0x178 | stack - 0x238 | w24
  let mut v41: u64; // d0 | stack - 0x140 | stack - 0x170
  let mut v42: *mut u64; // q0 | stack - 0x138 | stack - 0x168
  let mut v43: u64; // d1 | stack - 0x130 | stack - 0x160
  let mut v44: u64; // q1 | stack - 0x128 | stack - 0x158
  let mut v45: u64; // d0 | q0 | stack - 0x140 | stack - 0x170 | stack - 0x2c0 | x25
  let mut v46: *mut u64; // d0 | q0 | stack - 0x138 | stack - 0x168 | stack - 0x250 | stack - 0x2b8 | stack - 0xd0 | x10 | x8 | x9
  let mut v47: u64; // d0 | d1 | q0 | stack - 0x130 | stack - 0x160 | stack - 0x248 | stack - 0x2b0 | stack - 0xc8 | x10 | x23 | x24 | x9
  let mut v48: u64; // d0 | q0 | q1 | stack - 0x128 | stack - 0x148 | stack - 0x158 | stack - 0x2a8 | x11 | x22 | x25 | x9
  let mut v49: *mut (); // d0 | d1 | q0 | stack - 0x120 | stack - 0x2a0 | x26 | x9
  let mut v50: *mut u64; // d0 | q0 | q1 | stack - 0x118 | stack - 0x250 | stack - 0x298 | stack - 0xd0 | x1 | x10 | x20 | x9
  let mut v51: u64; // d0 | q0 | stack - 0x110 | stack - 0x248 | stack - 0x290 | stack - 0xc8 | x10 | x24 | x28 | x9
  let mut v52: u64; // d0 | q0 | stack - 0x108 | stack - 0x240 | stack - 0x288 | stack - 0x2d0 | stack - 0xc0 | x24 | x8 | x9
  let mut v53: u64; // d0 | stack - 0x100 | stack - 0x280 | x21
  let mut v54: u64; // q0 | stack - 0x278 | stack - 0xf8 | x23
  let mut v55: u64; // d0 | d1 | stack - 0x270 | stack - 0xf0 | x27 | x28 | x8
  let mut v56: u64; // d0 | q0 | q1 | stack - 0x268 | stack - 0xe8 | x1 | x20
  let mut v57: u64; // d0 | q0 | stack - 0x260 | stack - 0xe0 | x0
  let mut v58: u64; // q0 | stack - 0x258 | stack - 0xd8 | x1 | x9
  let mut v59: *mut u64; // d0 | stack - 0x250 | stack - 0xd0
  let mut v60: u64; // q0 | stack - 0x248 | stack - 0xc8
  let mut v61: u64; // d0 | stack - 0x240 | stack - 0xc0
  let mut v62: u64; // q0 | stack - 0x238 | stack - 0xb8
  let mut v63: u64; // d0 | stack - 0xb0
  let mut v64: u64; // q0 | stack - 0xa8
  let mut v65: u64; // d0 | stack - 0xa0
  let mut v66: u64; // q0 | stack - 0x98
  let mut v67: u64; // d0 | stack - 0x90
  let mut v68: u64; // q0 | stack - 0x88
  let mut v69: i64; // d0 | stack - 0x128 | stack - 0x80
  let mut v70: *mut (); // q0 | stack - 0x120 | stack - 0x78
  
  if a2 <= 0x100000 {
    __RINvXs4_NtCsaxfp2fnB50Q_4toml2deNtB6_12DeserializerNtNtCslyhr8wrNgdB_10serde_core2de12Deserializer18deserialize_structNtNvXNvNtCshTRkAf01xzq_14agent_profiles6legacy1__NtB1Z_21LegacyProfileSettingsNtBP_11Deserialize11deserialize9___VisitorEB21_(&mut v12,a1,a2,0x1086b8db7,0x15,0x10987a9a8,7);
    v20 = v12;
    if v12 == 0xfffffffffffffffe {
      v7 = v55;
      v20 = v54;
      v18 = v53;
      v6 = v52;
      v5 = v51;
      v16 = v50;
      v4 = v49;
      v3 = v48;
      if 0 <= (v50 as i64) { // branch-flip
        if v50 == core::ptr::null_mut__ {
          v17 = 0x1 as *mut ();
// label_104af66c0:
          if v3 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3,1);
          }
          if v20 - 1 <= 0xfffffffffffffffd {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v20,1);
          }
          if v18 != 0 {
            v19 = (v6 + 8) as *mut u64;
            loop {
              if v19[-1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v19,v19[-1],1);
              }
              v19 = &mut v19[3];
              v18 -= 1;
              if !(v18 != 0) {
                break;
              }
            }
          }
          if v5 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5 * 0x18,8);
          }
          (*a0).field_0x10 = v16;
          *((*a0).field_0x18 as *mut *mut ()) = v17;
          (*a0).field_0x20 = v16 as u64;
          (*a0).field_0x0 = dat_107e252d0;
          *((*a0).field_0x8 as *mut u64) = dat_107e252d8;
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v21 = 1;
        v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v16,1) as *mut ();
        if v17 != core::ptr::null_mut__ {
          memcpy(v17,v4,v16 as u64);
          /* kuna: unstructured goto to label_104af66c0 */ panic!("kuna: unstructured goto to label_104af66c0");
        }
      }
      else {
        v21 = 0;
        v20 = v12;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v21,v16);
    }
    v11 = v58;
    v10 = v57;
    v9 = v56;
    v8 = v55;
    v7 = v54;
    v6 = v53;
    v5 = v51;
    v19 = v50;
    v4 = v49;
    v3 = v48;
    v18 = v47;
    v16 = v46;
    v21 = v45;
    v13 = v59;
    v22 = v60;
    v23 = v61;
    v24 = v62;
    if (v53 != 0xffffffffffffffff && (v56 != 0xffffffffffffffff)) {
      *((*a0).field_0x8 as *mut u64) = 0x8000000000000001;
      (*a0).field_0x0 = 0xfffffffffffffffe;
    }
    else {
      if (v56 == 0xffffffffffffffff || (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v57,v58),8) != 0)) {
        __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtBc_6string6StringNtNtCshTRkAf01xzq_14agent_profiles6legacy19LegacyModelSettingsE6removeeEB1x_(&mut v12,&mut v13,0x1086b8eb7,3);
        v36 = v12;
        if v12 != 0xffffffffffffffff { // branch-flip
          v25 = v45;
          v26 = v46;
          v69 = v48;
          v70 = v49;
          v20 = v47;
        }
        else {
          v20 = 0xffffffffffffffff;
        }
        v27 = v21;
        v29 = v18;
        v30 = v3;
        v28 = v16;
        v31 = v4;
        v2 = v24 as u8;
        v32 = v19;
        v33 = v5;
        v34 = v52;
        v35 = v8;
        v52 = v23;
        if v13 == core::ptr::null_mut__ {
          v52 = 0;
        }
        v12 = (v13 != core::ptr::null_mut__) as u64;
        v45 = 0;
        v46 = v13;
        v47 = v22;
        v49 = core::ptr::null_mut__;
        v50 = v13;
        v51 = v22;
        v48 = v12;
        __RINvXs1o_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB7_8BTreeMapNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB19_B1u_EE9from_iterINtNtNtB2K_8adapters3map3MapINtB7_8IntoIterB19_NtNtB1y_6legacy19LegacyModelSettingsENCNvB4L_18parse_profile_files0_0EEB1y_(v14,&mut v12);
        v40 = v2;
        v37 = v25;
        v38 = v26;
        v1._8_8_ = v70 as u64;
        v1._0_8_ = v69;
        v39 = v20;
        __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file24resolve_profile_settings(&mut v12,v15);
        v41 = v45;
        v42 = v46;
        v43 = v47;
        v44 = v48;
        if v12 != 0xfffffffffffffffe {
          (*a0).field_0x88 = v61;
          (*a0).field_0x90 = v62;
          (*a0).field_0x98 = v63;
          (*a0).field_0xa0 = v64;
          (*a0).field_0xa8 = v65;
          (*a0).field_0xb0 = v66;
          (*a0).field_0xb8 = v67;
          (*a0).field_0xc0 = v68;
          (*a0).field_0x48 = v53;
          (*a0).field_0x50 = v54;
          (*a0).field_0x58 = v55;
          (*a0).field_0x60 = v56;
          (*a0).field_0x68 = v57;
          (*a0).field_0x70 = v58;
          (*a0).field_0x78 = v59 as u64;
          (*a0).field_0x80 = v60;
          (*a0).field_0x28 = v49 as u64;
          (*a0).field_0x30 = v50 as u64;
          (*a0).field_0x38 = v51;
          (*a0).field_0x40 = v52;
          *((*a0).field_0x8 as *mut u64) = v45;
          (*a0).field_0x10 = v46;
          *((*a0).field_0x18 as *mut u64) = v47;
          (*a0).field_0x20 = v48;
          (*a0).field_0xc8 = v9;
          (*a0).field_0xd0 = v10;
          (*a0).field_0xd8 = v11;
          (*a0).field_0x0 = v12;
          return;
        }
        (*a0).field_0x8[0] = v45 as u8;
        (*a0).field_0x8[1] = ((v45 as u64) >> 8) as u8;
        (*a0).field_0x8[2] = ((v45 as u64) >> 0x10) as u8;
        (*a0).field_0x8[3] = ((v45 as u64) >> 0x18) as u8;
        (*a0).field_0x8[4] = ((v45 as u64) >> 0x20) as u8;
        (*a0).field_0x8[5] = ((v45 as u64) >> 0x28) as u8;
        (*a0).field_0x8[6] = ((v45 as u64) >> 0x30) as u8;
        (*a0).field_0x8[7] = ((v45 as u64) >> 0x38) as u8;
        (*a0).field_0x10 = v46;
        (*a0).field_0x18[0] = v47 as u8;
        (*a0).field_0x18[1] = (v47 >> 8) as u8;
        (*a0).field_0x18[2] = (v47 >> 0x10) as u8;
        (*a0).field_0x18[3] = (v47 >> 0x18) as u8;
        (*a0).field_0x18[4] = (v47 >> 0x20) as u8;
        (*a0).field_0x18[5] = (v47 >> 0x28) as u8;
        (*a0).field_0x18[6] = (v47 >> 0x30) as u8;
        (*a0).field_0x18[7] = (v47 >> 0x38) as u8;
        (*a0).field_0x20 = v48;
        (*a0).field_0x0 = 0xfffffffffffffffe;
        if v9 == 0xffffffffffffffff {
          return;
        }
        if v9 == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v9,1);
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut u64;
      if v16 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *(&mut v16[2] as *mut u16) = 0x656c;
      *v16 = dat_1086b8df6;
      v16[1] = dat_1086b8dfe;
      (*a0).field_0x8[0] = dat_1086b8d40;
      (*a0).field_0x8[1] = dat_1086b8d41;
      (*a0).field_0x8[2] = dat_1086b8d42;
      (*a0).field_0x8[3] = dat_1086b8d43;
      (*a0).field_0x8[4] = dat_1086b8d44;
      (*a0).field_0x8[5] = dat_1086b8d45;
      (*a0).field_0x8[6] = dat_1086b8d46;
      (*a0).field_0x8[7] = dat_1086b8d47;
      (*a0).field_0x10 = dat_1086b8d48 as *mut u64;
      *((*a0).field_0x18 as *mut *mut u64) = v16;
      (*a0).field_0x20 = 0x12;
      (*a0).field_0x0 = 0xfffffffffffffffe;
    }
    if v20 - 1 < 0xfffffffffffffffe {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v20,1);
    }
    if v18 - 1 < 0xfffffffffffffffe {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v18,1);
    }
    if (v19 != 0xffffffffffffffff as *mut u64 && (v19 != core::ptr::null_mut__)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v19,1);
    }
    if (v6 != 0xffffffffffffffff && (v6 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v6,1);
    }
    if v9 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v9,1);
    }
    if v13 == core::ptr::null_mut__ {
      v52 = 0;
    }
    else {
      v45 = 0;
      v46 = v13;
      v47 = v22;
      v49 = core::ptr::null_mut__;
      v50 = v13;
      v51 = v22;
      v52 = v23;
    }
    v12 = (v13 != core::ptr::null_mut__) as u64;
    v48 = v12;
    __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1w_(&mut v12);
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u64;
  if v16 != core::ptr::null_mut__ {
    *(&mut v16[1] as *mut u32) = 0x656c6966;
    *v16 = dat_1086b8eab;
    (*a0).field_0x10 = v16;
    *((*a0).field_0x18 as *mut u64) = dat_1086b8d50;
    (*a0).field_0x20 = dat_1086b8d58;
    (*a0).field_0x0 = dat_107ddb6e0;
    *((*a0).field_0x8 as *mut u64) = dat_107ddb6e8;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12);
}
