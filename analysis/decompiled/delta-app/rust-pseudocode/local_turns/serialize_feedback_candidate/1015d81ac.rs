// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: local_turns::serialize_feedback_candidate
// Address: 0x1015d81ac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsaMBZRxWanwt_11local_turns28serialize_feedback_candidate(mut a0: *mut i64, mut a1: *mut struct_92, mut a2: i64, mut a3: *mut i64, mut a4: *mut i64, mut a5: *mut i64) // return-dupe
{
  let mut v1: i64; // x1 | x21
  let mut v2: bool; // stack - 0xef | w8
  let mut v3: u64; // stack - 0x1b0
  let mut v4: u64; // stack - 0x108
  let mut v5: *mut u64; // stack - 0x190 | stack - 0xe8 | x8
  let mut v6: i64; // stack - 0xa0 | x1 | x2 | x24 | x8
  let mut v7: u64; // stack - 0x198
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x148 | stack - 0x150 | stack - 0x198 | stack - 0x1a8 | stack - 0x1b0
  let mut v9: [u8; 8]; // q0 | q1 | ram 0x10774e700 | stack - 0xf0 | w8
  let mut v10: i64; // q1 | stack - 0x160 | x0
  let mut v11: *mut i64; // d0 | stack - 0x150 | stack - 0x98 | x0 | x8 | x9
  let mut v12: *mut u64; // stack - 0x190 | x0
  let mut v13: u64; // x0
  let mut v14: *mut [u8; 16]; // x0
  let mut v15: *mut i64; // stack - 0x98 | x0 | x20 | x8
  let mut v16: i64; // x1
  let mut v17: i64; // x1 | x21 | x9
  let mut v18: u64; // x9
  let mut v19: i64; // x20
  let mut v20: *mut [u8; 16]; // x25
  let mut v21: [u8; 16]; // x1:x0
  let mut v22: *mut [u8; 16]; // stack - 0x1a8 | x0
  let mut v23: u64; // stack - 0x1a0 | x8
  let mut v24: *mut u64; // stack - 0x190 | x0
  let mut v25: u64; // stack - 0x188 | x8
  let mut v26: u64; // stack - 0x180
  let mut v27: u64; // d0 | stack - 0x178
  let mut v28: [u8; 16]; // d1 | q0 | q1 | ram 0x1095a4c48 | stack - 0x170
  let mut v29: i64; // stack - 0x158 | x1 | x8
  let mut v30: i64; // d1 | stack - 0x140 | stack - 0x188 | stack - 0x1a0 | stack - 0x88 | stack - 0xf8 | x8
  let mut v31: u64; // q1 | stack - 0x138 | stack - 0x80
  let mut v32: [u8; 16]; // q0 | stack - 0x130 | stack - 0x78
  let mut v33: [u8; 16]; // q1 | stack - 0x120 | stack - 0x68
  let mut v34: u64; // stack - 0x110 | stack - 0x58 | x8
  let mut v35: *mut u64; // stack - 0x100 | x0
  let mut v36: u64; // stack - 0xf8 | x8
  let mut v37: [u8; 16]; // q0 | stack - 0x180 | stack - 0x188 | stack - 0xe0 | x8
  let mut v38: u64; // d0 | stack - 0x178 | stack - 0xd0
  let mut v39: u64; // q0 | stack - 0x170 | stack - 0xc8
  let mut v40: u64; // d1 | stack - 0x168 | stack - 0xc0
  let mut v41: i64; // q1 | stack - 0x160 | stack - 0xb8
  let mut v42: i64; // stack - 0x158 | stack - 0xb0 | x8
  let mut v43: i64; // q0 | stack - 0x148 | stack - 0x90 | x10 | x9
  let mut v44: i64; // d1 | stack - 0x88 | x8
  let mut v45: u64; // q1 | stack - 0x80
  let mut v46: [u8; 16]; // q0 | stack - 0x78
  let mut v47: [u8; 16]; // q1 | stack - 0x68
  let mut v48: u64; // stack - 0x58 | x8
  
  if (*a1).field_0x0 < 0 {
    /* kuna: unstructured goto to label_1015d85f0 */ panic!("kuna: unstructured goto to label_1015d85f0");
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u64;
  if v12 != core::ptr::null_mut__ { // branch-flip
    *v12 = 0x736567617373656d;
    v7 = 8;
    v24 = v12;
    v25 = 8;
    if a4 <= a3 { // branch-flip
      if a3 < a5 {
        /* kuna: unstructured goto to label_1015d8634 */ panic!("kuna: unstructured goto to label_1015d8634");
      }
      v20 = &mut v4 as *mut [u8; 16];
      v11 = (a2 + a4 as i64 * 0x48) as *mut i64;
      v43 = a2 + a5 as i64 * 0x48;
      v44 = a2 + a3 as i64 * 0x48;
      v6 = a2;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB23_6cloned6ClonedINtNtB23_5chain5ChainINtNtNtB27_5slice4iter4IterBU_EB3u_EENvYBU_INtNtB27_7convert4IntoBU_E4intoEE9from_iterCsaMBZRxWanwt_11local_turns(&mut v5,&mut v6);
      v9._0_8_ = 0x8000000000000004;
      v13 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&mut a1[1],&mut v7);
      v8._0_8_ = v7;
      v8._8_8_ = v24 as *mut [u8; 16];
      v30 = v25;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsaMBZRxWanwt_11local_turns(&mut v6,a1,v13,v8,v9);
      v8._8_8_ = v43 as *mut [u8; 16];
      v8._0_8_ = v11 as u64;
      v30 = v44;
      v31 = v45;
      v32._0_16_ = v46._0_16_;
      v33._0_16_ = v47._0_16_;
      v34 = v48;
      if v11 != 0xffffffffffffffff as *mut i64 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsaMBZRxWanwt_11local_turns(v8);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut [u8; 16];
      if v14 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1015d86a0 */ panic!("kuna: unstructured goto to label_1015d86a0");
      }
      *v14 = dat_107d9c480;
      v3 = 0x10;
      v22 = v14;
      v23 = 0x10;
      a3 = (*dat_1099fcff8)() as *mut i64;
      if *(&mut a3[2] as *mut u8) != 0x1 {
        /* kuna: unstructured goto to label_1015d864c */ panic!("kuna: unstructured goto to label_1015d864c");
      }
      v10 = *a3;
      v29 = a3[1];
    }
    else {
      __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,a4,a3,0x1095a6950);
// label_1015d8634:
      __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(a5,a3,a3,0x1095a6938);
// label_1015d864c:
      v21 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v29 = SUB168(v21,8);
      v10 = SUB168(v21,0);
      a3[1] = v29;
      *(&mut a3[2] as *mut u8) = 1;
    }
    *a3 = v10 + 1;
    v7 = 0;
    v24 = 0x8 as *mut u64;
    v25 = 0;
    v27 = SUB168(dat_1095a4c38,8);
    v26 = SUB168(dat_1095a4c38,0);
    v28._0_16_ = dat_1095a4c48;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut u64;
    if v12 != core::ptr::null_mut__ {
      *v12 = dat_107d9eadc;
      v12[1] = CONCAT35(dat_107d9eae9,dat_107d9eae4);
      *((v12 as i64 + 0xd) as *mut u64) = CONCAT53(dat_107d9eaec,dat_107d9eae9);
      v4 = 0x15;
      v35 = v12;
      v36 = 0x15;
      v9._0_16_ = dat_10774e700;
      v37._0_8_ = a5 as i64 - a4 as i64;
      v13 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&mut v10,&mut v4);
      v8._0_16_ = *v20;
      v30 = v36;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsaMBZRxWanwt_11local_turns(&mut v6,&mut v7,v13,v8,v9);
      v8._0_16_ = v20[7];
      v30 = *(v20[8] as *mut i64);
      v31 = *((v20[8] as i64 + 8) as *mut u64);
      v32._0_16_ = v20[9];
      v33._0_16_ = v20[10];
      v34 = v48;
      if *(v20[7] as *mut i64) != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsaMBZRxWanwt_11local_turns(v8);
      }
      v38 = v27;
      v39 = v28._0_8_;
      v40 = v28._8_8_;
      v41 = v10;
      v42 = v29;
      v37._8_8_ = v26;
      v37._0_8_ = v25;
      v5 = v24;
      v9._0_8_ = v7 as [u8; 8];
      v13 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&mut a1[1],&mut v3);
      v8._0_8_ = v3;
      v8._8_8_ = v22;
      v30 = v23;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsaMBZRxWanwt_11local_turns(&mut v6,a1,v13,v8,v9);
      v8._0_16_ = v20[7];
      v30 = *(v20[8] as *mut i64);
      v31 = *((v20[8] as i64 + 8) as *mut u64);
      v32._0_16_ = v20[9];
      v33._0_16_ = v20[10];
      v34 = v48;
      if *(v20[7] as *mut i64) != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsaMBZRxWanwt_11local_turns(v8);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut i64;
      if v15 != core::ptr::null_mut__ {
        v6 = 0x80;
        v11 = v15;
        v8._0_8_ = &mut v6 as u64;
        v17 = (*a1).field_0x30;
        *(v15 as *mut u8) = 0x7b;
        v43 = 1;
        v2 = v17 != 0;
        if !v2 {
          *((v15 as i64 + 1) as *mut u8) = 0x7d;
          v43 = 2;
        }
        v9._0_8_ = (CONCAT71(SUB167(v9._0_16_,2),v2) << 8) as [u8; 8];
        v5 = v8 as *mut u64;
        v19 = (*a1).field_0x10 * 0x68;
        v17 = (*a1).field_0x8;
        loop {
          if v19 == 0 {
            if v9[0] & 1 != 0 { // branch-flip
              __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_code_,0x28,0x1095a7090);
              v15 = core::ptr::null_mut__;
              v17 = v16;
// label_1015d8678:
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsaMBZRxWanwt_11local_turns(v15,v17,1,1,1);
              v17 = v15[2];
// label_1015d8548:
              *((v15[1] + v17) as *mut u8) = 0x7d;
              v15[2] = v17 + 1;
            }
            else if v9[1] != b'\0' {
              v15 = *v5 as *mut i64;
              v17 = v15[2];
              if *v15 == v17 {
                /* kuna: unstructured goto to label_1015d8678 */ panic!("kuna: unstructured goto to label_1015d8678");
              }
              /* kuna: unstructured goto to label_1015d8548 */ panic!("kuna: unstructured goto to label_1015d8548");
            }
            v15 = v11;
            if v6 != -1 {
              *a0 = v6;
              a0[1] = v11 as i64;
              a0[2] = v43;
              return;
            }
            /* kuna: unstructured goto to label_1015d8578 */ panic!("kuna: unstructured goto to label_1015d8578");
          }
          v1 = v17 + 0x68;
          v15 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryNtNtBR_6string6StringNtNtB8_5value5ValueECsaMBZRxWanwt_11local_turns(v9,v17,v17 + 0x18) as *mut i64;
          v19 -= 0x68;
          v17 = v1;
          if !(v15 == core::ptr::null_mut__) {
            break;
          }
        }
        if v6 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v6,1);
        }
// label_1015d8578:
        if *v15 != 1 { // branch-flip
          if (*v15 == 0 && (v15[2] != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[1],v15[2],1);
          }
        }
        else {
          v18 = v15[1] & 3;
          if 2 <= v18 - 2 && v18 != 0 {
            v11 = (v15[1] - 1) as *mut i64;
            v6 = CONCAT71(v6._1_7_,3);
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v11);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,0x28,8);
// label_1015d85f0:
        *(&mut a0[1] as *mut u8) = 1;
        *a0 = -1;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
// label_1015d86a0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
}
