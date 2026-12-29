// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::inline_refs_recursive
// Address: 0x103391cc0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsjRfj4QlNGuc_5tools21inline_refs_recursive(mut a0: *mut [u8; 16], mut a1: i64, mut a2: i64, mut a3: *mut i64) -> i64 // early-return x2
{
  let mut v1: *mut (); // x26
  let mut v2: [u8; 16]; // q0 | stack - 0x1e0
  let mut v3: [u8; 16]; // d0 | q1 | stack - 0x170 | stack - 0x1af | stack - 0x1b0 | stack - 0x1b8 | stack - 0xc0 | w8 | x8
  let mut v4: [u8; 16]; // stack - 0xf8 | x1:x0
  let mut v5: u64; // d1 | ram 0x109699e18
  let mut v6: u64; // q1 | ram 0x109699e20
  let mut v7: u64; // stack - 0x100 | stack - 0x1d0 | stack - 0x1e0 | x24
  let mut v8: u8; // stack - 0x1b0 | w8
  let mut v9: i64; // stack - 0x1b8 | x8
  let mut v10: [u8; 24]; // stack - 0x120
  let mut v11: [[u8; 16]; 4]; // q0 | stack - 0x100 | stack - 0x1d0 | stack - 0x1e0 | w8 | x24
  let mut v12: *mut i64; // stack - 0x108 | stack - 0x1d8 | x0 | x25
  let mut v13: i64; // d0 | stack - 0x170 | stack - 0xb8 | x8
  let mut v14: u64; // stack - 0x1c8 | x11
  let mut v15: i64; // x0 | x1 | x21 | x25 | x8
  let mut v16: *mut (); // x0
  let mut v17: *mut i64; // stack - 0x1d8 | x0 | x21 | x8
  let mut v18: *mut u64; // x0 | x27 | x8
  let mut v19: i64; // x8
  let mut v20: *mut [u8; 16]; // x8
  let mut v21: u64; // stack - 0x100 | stack - 0x1d0 | stack - 0x1e0 | x1 | x24 | x8 | x9
  let mut v22: i64; // x1 | x9
  let mut v23: i64; // x0 | x19 | x22 | x23 | x28
  let mut v24: i64; // x0 | x1 | x19 | x2 | x20 | x21 | x22 | x23 | x24 | x25 | x8
  let mut v25: u64; // x23
  let mut v26: u64; // q0 | ram 0x109699e10 | x27
  let mut v27: *mut i64; // stack - 0x108 | stack - 0x1d8 | x0 | x25 | x8
  let mut v28: u64; // stack - 0x100 | stack - 0x1d0 | stack - 0x1e0 | x24 | x9
  let mut v29: u64; // stack - 0x1c0 | x10
  let mut v30: [u8; 7]; // stack - 0x1af
  let mut v31: u64; // q0 | stack - 0x1a8
  let mut v32: u64; // stack - 0x1a0
  let mut v33: u64; // d0 | stack - 0x198
  let mut v34: u64; // q0 | stack - 0x190
  let mut v35: u64; // d1 | stack - 0x188
  let mut v36: u64; // q1 | stack - 0x180
  let mut v37: u64; // stack - 0x178 | x8
  let mut v38: u64; // q0 | stack - 0x168 | stack - 0xb0
  let mut v39: u64; // d1 | stack - 0x160 | stack - 0xa8
  let mut v40: u64; // q1 | stack - 0x158 | stack - 0xa0
  let mut v41: u64; // stack - 0x130 | stack - 0x78 | x8
  let mut v42: [u8; 16]; // d1 | q0 | stack - 0x160 | stack - 0x168 | stack - 0x1a0 | stack - 0x1a8 | stack - 0xb0
  let mut v43: u64; // d0 | q1 | stack - 0x158 | stack - 0x198 | stack - 0xa0
  let mut v44: u64; // q0 | stack - 0x190 | stack - 0x98
  let mut v45: u64; // d1 | stack - 0x188 | stack - 0x90
  let mut v46: u64; // q1 | stack - 0x180 | stack - 0x88
  let mut v47: u64; // stack - 0x178 | stack - 0x80 | x8
  let mut v48: u64; // stack - 0x130 | stack - 0x78 | x8
  
  v21 = *(*a0 as *mut u64) ^ 0x8000000000000000;
  if 0 <= (*(*a0 as *mut u64) as i64) {
    v21 = 5;
  }
  if v21 != 5 {
    if v21 != 4 {
      return 0;
    }
    if *(&mut a0[1][8] as *mut i64) != 0 {
      v23 = *(a0[1] as *mut i64);
      v24 = *(&mut a0[1][8] as *mut i64) * 0x48;
      loop {
        v15 = __RNvCsjRfj4QlNGuc_5tools21inline_refs_recursive(v23,a1,a2,a3);
        if v15 != 0 {
          return v15;
        }
        v23 += 0x48;
        v24 -= 0x48;
        if !(v24 != 0) {
          break;
        }
      }
      return 0;
    }
    return 0;
  }
  v4._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECsjRfj4QlNGuc_5tools(a0,__ref_,4);
  v21 = SUB168(v4._0_16_,8);
  if SUB168(v4._0_16_,0) != 1 {
    if *(a0[1] as *mut i64) == 0 {
      return 0;
    }
    v23 = *((*a0 as i64 + 8) as *mut i64);
    v24 = v23 + *(a0[1] as *mut i64) * 0x68;
// label_103391e94:
    loop {
      v15 = __RNvCsjRfj4QlNGuc_5tools21inline_refs_recursive(v23 + 0x18,a1,a2,a3);
      if v15 != 0 {
        return v15;
      }
      v23 += 0x68;
      if !(v23 != v24) {
        break;
      }
    }
    return 0;
  }
  v25 = *(a0[1] as *mut u64);
  if v25 <= v21 {
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v21,v25,0x10968fe20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v23 = *((*a0 as i64 + 8) as *mut i64);
  v24 = v23 + v21 * 0x68;
  if *((v24 + 0x18) as *mut i64) != -0x7ffffffffffffffd {
    v24 = v23 + v25 * 0x68;
    /* kuna: unstructured goto to label_103391e94 */ panic!("kuna: unstructured goto to label_103391e94");
  }
  v1 = *((v24 + 0x28) as *mut *mut ());
  v21 = *((v24 + 0x30) as *mut u64);
  if a3[2] != 0 {
    v24 = a3[2] * 0x18;
    v18 = (a3[1] + 0x10) as *mut u64;
    loop {
      if (*v18 == v21 && (v16 = v18[-1] as *mut (), memcmp(v16,v1,v21) == 0)) {
        v17 = (*dat_1099fcff8)() as *mut i64;
        if *(&mut v17[2] as *mut u8) != 0x1 { // branch-flip
          v4._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v15 = SUB168(v4._0_16_,8);
          v24 = SUB168(v4._0_16_,0);
          *(&mut v17[2] as *mut u8) = 1;
          *v17 = v24 + 1;
          v17[1] = v15;
          v22 = *(a0[2] as *mut i64);
        }
        else {
          v24 = *v17;
          v15 = v17[1];
          *v17 = v24 + 1;
          v22 = *(a0[2] as *mut i64);
        }
        if v22 != 0 {
          v19 = v22 * 8 + 8;
          v22 = v22 + v19 + 9;
          if v22 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a0[1][8] as *mut i64) - v19,v22,8);
            v23 = *((*a0 as i64 + 8) as *mut i64);
            v25 = *(a0[1] as *mut u64);
          }
        }
        if v25 != 0 {
          v23 += 0x18;
          loop {
            if *((v23 + -0x18) as *mut i64) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v23 + -0x10) as *mut u64),*((v23 + -0x18) as *mut i64),1);
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(v23);
            v23 += 0x68;
            v25 -= 1;
            if !(v25 != 0) {
              break;
            }
          }
        }
        if *(*a0 as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a0 as i64 + 8) as *mut u64),*(*a0 as *mut i64) * 0x68,8);
        }
        *(*a0 as *mut u64) = 0;
        *((*a0 as i64 + 8) as *mut u64) = 8;
        *(a0[1] as *mut u64) = 0;
        v6 = dat_109699e20;
        v5 = dat_109699e18;
        v26 = dat_109699e10;
        *(&mut a0[1][8] as *mut u64) = dat_109699e08;
        *(a0[2] as *mut u64) = v26;
        *(&mut a0[2][8] as *mut u64) = v5;
        *(a0[3] as *mut u64) = v6;
        *(&mut a0[3][8] as *mut i64) = v24;
        *(a0[4] as *mut i64) = v15;
        return 0;
      }
      v18 = &mut v18[3];
      v24 -= 0x18;
      if !(v24 != 0) {
        break;
      }
    }
  }
  if 0 <= (v21 as i64) {
    /* kuna: unstructured goto to label_103391ef0 */ panic!("kuna: unstructured goto to label_103391ef0");
  }
  v26 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v26,v21);
// label_103391ef0:
    if v21 == 0 {
      v7 = 0;
      v27 = 0x1 as *mut i64;
      v28 = 0;
      v12 = 0x1 as *mut i64;
      v4._8_8_ = 0;
      v4._0_8_ = v11[0]._8_8_;
      v11[0]._0_16_ = v4._0_16_ << 0x40;
      /* kuna: unstructured goto to label_103392314 */ panic!("kuna: unstructured goto to label_103392314");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = 1;
    v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v21,1) as *mut i64;
    if !(v27 == core::ptr::null_mut__) {
      break;
    }
  }
  memcpy(v27,v1,v21);
  v12 = v27;
  v11[0]._0_8_ = v21;
  v7 = v21;
  v28 = v21;
  if 8 <= v21 { // branch-flip
    if *v27 != 0x2f73666564242f23 { // branch-flip
      if (v21 <= 0xd || (*v27 != 0x696e696665642f23 || *((v27 as i64 + 6) as *mut i64) != 0x2f736e6f6974696e)) {
        /* kuna: unstructured goto to label_103392314 */ panic!("kuna: unstructured goto to label_103392314");
      }
      v15 = -0xe;
      v29 = 0xb;
      v22 = 0xe;
      v14 = 0x107e8f167;
      v24 = a2;
    }
    else {
      v15 = -8;
      v29 = 5;
      v22 = 8;
      v14 = 0x107e8f162;
      v24 = a1;
    }
    if (v24 != 0 && (v18 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(v27 as i64 + v22,v15 + v21,v24) as *mut u64, v18 != core::ptr::null_mut__)) {
      v21 = *v18 ^ 0x8000000000000000;
      if 0 <= (*v18 as i64) {
        v21 = 5;
      }
      if 3 <= (v21 as i64) { // branch-flip
        if v21 != 3 { // branch-flip
          if v21 != 4 { // branch-flip
            __RNvXNtCsdUSM20XaA0S_8indexmap3mapINtB2_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(&mut v9,v18);
            if 0 <= v9 {
              v24 = 0;
              loop {
                v15 = v23 + v24;
                if (*((v15 + 0x10) as *mut i64) != 4 || (**((v15 + 8) as *mut *mut i32) != 0x66657224)) {
                  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,v23 + v24);
                  v21 = *((v15 + 0x18) as *mut u64) ^ 0x8000000000000000;
                  if 0 <= (*((v15 + 0x18) as *mut u64) as i64) {
                    v21 = 5;
                  }
                  if 3 <= (v21 as i64) { // branch-flip
                    if v21 != 3 { // branch-flip
                      if v21 != 4 { // branch-flip
                        __RNvXNtCsdUSM20XaA0S_8indexmap3mapINtB2_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(&mut v12,v15 + 0x18);
                      }
                      else {
                        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(v11,v23 + v24 + 0x20);
                        v12 = 0x8000000000000004 as *mut i64;
                      }
                    }
                    else {
                      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,v23 + v24 + 0x20);
                      v12 = 0x8000000000000003 as *mut i64;
                    }
                  }
                  else if v21 != 0 { // branch-flip
                    if v21 != 1 { // branch-flip
                      v11[0]._0_16_ = *((v23 + v24 + 0x20) as *mut [u8; 16]);
                      v12 = 0x8000000000000002 as *mut i64;
                    }
                    else {
                      v11[0][0] = *((v23 + v24 + 0x20) as *mut u8);
                      v12 = 0x8000000000000001 as *mut i64;
                    }
                  }
                  else {
                    v12 = 0x8000000000000000 as *mut i64;
                  }
                  __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsjRfj4QlNGuc_5tools(v3,&mut v9,v10,&mut v12);
                  v13 = v3._8_8_;
                  v38 = v42._0_8_;
                  v39 = v42._8_8_;
                  v40 = v43;
                  v41 = v48;
                  if v3._8_8_ != -1 {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(&mut v13);
                  }
                }
                v24 += 0x68;
                if !(v25 * 0x68 - v24 != 0) {
                  break;
                }
              }
            }
          }
          else {
            __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(&mut v8,&mut v18[1]);
            v9 = -0x7ffffffffffffffc;
          }
        }
        else {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,&mut v18[1]);
          v9 = -0x7ffffffffffffffd;
        }
      }
      else if v21 != 0 { // branch-flip
        if v21 != 1 { // branch-flip
          v9 = -0x7ffffffffffffffe;
          v31 = v18[2];
          v30 = (v18[1] >> 8) as [u8; 7];
          v8 = v18[1] as u8;
        }
        else {
          v8 = *(&mut v18[1] as *mut u8);
          v9 = -0x7fffffffffffffff;
        }
      }
      else {
        v9 = -0x8000000000000000;
      }
      v43 = v33;
      v44 = v34;
      v45 = v35;
      v46 = v36;
      v47 = v37;
      v42._8_8_ = v32;
      v42._0_8_ = v31;
      v3[8] = v8;
      v3._0_8_ = v9;
      v3._9_7_ = v30;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(a0);
      *(a0[2] as *mut u64) = v43;
      *(&mut a0[2][8] as *mut u64) = v44;
      *(a0[3] as *mut u64) = v45;
      *(&mut a0[3][8] as *mut u64) = v46;
      *(a0[4] as *mut u64) = v47;
      *a0 = v3._0_16_;
      a0[1] = v42._0_16_;
      v23 = a3[2];
      if v23 == *a3 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(a3);
      }
      v20 = (a3[1] + v23 * 0x18) as *mut [u8; 16];
      v2._8_8_ = v27 as u64;
      v2._0_8_ = v7;
      *(v20[1] as *mut u64) = v28;
      *v20 = v2._0_16_;
      a3[2] = v23 + 1;
      v23 = __RNvCsjRfj4QlNGuc_5tools21inline_refs_recursive(a0,a1,a2,a3);
      if a3[2] == 0 {
        return v23;
      }
      v24 = a3[2] + -1;
      a3[2] = v24;
      v18 = (a3[1] + v24 * 0x18) as *mut u64;
      v21 = *v18;
      if 0xfffffffffffffffd < v21 - 1 {
        return v23;
      }
      v17 = v18[1] as *mut i64;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v21,1); // return-dupe
      return v23;
    }
    v3._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools as u64;
    v3._0_8_ = &mut v14 as u64;
    v42._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
    v42._0_8_ = &mut v7 as u64;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x1093a8a00,v3);
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v3);
    v23 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECsjRfj4QlNGuc_5tools(&mut v12,v3);
    v21 = v7;
  }
  else {
// label_103392314:
    v3._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools as u64;
    v3._0_8_ = &mut v12 as u64;
    v23 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093ab5fb,v3);
  }
  if v21 == 0 {
    return v23;
  }
  v17 = v27;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v21,1);
  return v23;
}
