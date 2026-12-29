// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::proxy_switching_http_client::is_open_ai_compaction
// Address: 0x100dfca28; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_client21is_open_ai_compaction(mut a0: *mut ()) -> u64 // early-return x4
{
  let mut v1: *mut i64; // x19 | x8 | x9
  let mut v2: u8; // stack - 0x11c | stack - 0xe0 | tmpzr | w23 | w24 | w25 | w9 | zr
  let mut v3: u16; // w3
  let mut v4: bool; // tmp
  let mut v5: u64; // stack - 0x88 | x8
  let mut v6: u8; // stack - 0xe0 | w23
  let mut v7: [i64; 4]; // stack - 0x80 | x9
  let mut v8: *mut (); // stack - 0xa8 | x0 | x24 | x25 | x26 | x8
  let mut v9: u64; // stack - 0xc8 | x0 | x19 | x20 | x28
  let mut v10: u64; // stack - 0x110 | stack - 0x118 | stack - 0xa0 | x21 | x25 | x26 | x3 | x8
  let mut v11: i64; // stack - 0xc0 | x20 | x22 | x27 | x8 | x9
  let mut v12: *mut i64; // stack - 0xd8 | x0 | x19 | x20 | x9
  let mut v13: u64; // x21 | x3 | x8
  let mut v14: bool; // w22 | zr
  let mut v15: u32; // w23
  let mut v16: u32; // w23
  let mut v17: u32; // w23
  let mut v18: *mut (); // x24
  let mut v19: u8; // stack - 0x11c | tmpzr | w24 | w25 | zr
  let mut v20: u64; // stack - 0x110 | stack - 0x118 | stack - 0xa0 | x25 | x26 | x3
  let mut v21: u64; // x26
  let mut v22: u64; // x28
  let mut v23: [u8; 16]; // x1:x0
  let mut v24: [u8; 16]; // x1:x0
  let mut v25: *mut i64; // stack - 0x108 | stack - 0xd8 | x23 | x9
  let mut v26: u64; // stack - 0x100 | x8
  let mut v27: u64; // stack - 0x98 | stack - 0xf8 | x8
  let mut v28: i64; // stack - 0xd0 | stack - 0xf0 | x11 | x8
  let mut v29: i64; // stack - 0xb0 | stack - 0xe8 | x10 | x8
  let mut v30: [u8; 7]; // stack - 0xdf
  let mut v31: *mut i64; // stack - 0xd8 | x0 | x19 | x20 | x9
  let mut v32: i64; // stack - 0xd0 | x11
  let mut v33: u64; // stack - 0xc8 | x28
  let mut v34: i64; // stack - 0xc0 | x27 | x9
  let mut v35: u8; // stack - 0xb8 | w8
  let mut v36: [u8; 7]; // stack - 0xb7
  let mut v37: i64; // stack - 0xb0 | x10
  let mut v38: *mut (); // stack - 0xa8 | x0 | x24 | x26
  let mut v39: u64; // stack - 0x110 | stack - 0xa0 | x25 | x26
  let mut v40: u64; // stack - 0x98 | x8
  let mut v41: u16; // stack - 0x90
  
  if *((a0 as i64 + 0xb8) as *mut u8) != 0x2 {
    return 0;
  }
  v13 = *((a0 as i64 + 0xa0) as *mut u64);
  if (v13 != 0 || (*((a0 as i64 + 0x60) as *mut u8) != b'\0')) {
    v3 = *((a0 as i64 + 0xb0) as *mut u16);
    v10 = v3 as u64;
    v12 = *((a0 as i64 + 0x98) as *mut *mut i64);
    if v3 == 0xffff {
      v10 = v13;
      if v13 <= 1 {
        v10 = 1;
      }
      v1 = 0x107811141 as *mut i64;
      if v13 != 0 {
        v1 = v12;
      }
      v12 = v1;
      v13 = v10;
      /* kuna: unstructured goto to label_100dfcaf0 */ panic!("kuna: unstructured goto to label_100dfcaf0");
    }
    if v3 != 0 { // branch-flip
      if v13 <= v10 { // branch-flip
        if (v12 != core::ptr::null_mut__ && (v13 == v10)) {
// label_100dfcaf0:
          if v13 != 0x14 { // branch-flip
            if v13 != 0xc { // branch-flip
              v19 = 0;
            }
            else {
              v19 = *v12 == 0x74656c706d6f632f && *(&mut v12[1] as *mut i32) == 0x736e6f69;
            }
          }
          else {
            v19 = 0;
            if *v12 == 0x74656c706d6f632f && v12[1] == 0x6d6f632f736e6f69 {
              v19 = *(&mut v12[2] as *mut i32) == 0x74636170;
            }
          }
          /* kuna: unstructured goto to label_100dfcb74 */ panic!("kuna: unstructured goto to label_100dfcb74");
        }
      }
      else if 0xc0 <= *((v12 as i64 + v10) as *mut u8) {
        v13 = v10;
        /* kuna: unstructured goto to label_100dfcaf0 */ panic!("kuna: unstructured goto to label_100dfcaf0");
      }
    }
    else if v12 != core::ptr::null_mut__ {
      v19 = 0;
      v12 = 0x107811141 as *mut i64;
      v13 = 1;
      /* kuna: unstructured goto to label_100dfcb74 */ panic!("kuna: unstructured goto to label_100dfcb74");
    }
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v12,v13,0,v10,0x10955ff50);
    v38 = v18;
    v39 = v21;
    v33 = v22;
// label_100dfcc8c:
    v16 = v15;
    v11 = 0;
    v9 = v33;
// label_100dfcc90:
    if (v16 != 0 || (v39 != 0)) {
      v8 = v38;
      v20 = v39;
      if v10 as i32 != 0xffff { // branch-flip
        if v10 as i32 != 0 { // branch-flip
          if v39 <= v10 { // branch-flip
            if (v38 == core::ptr::null_mut__ || (v39 != v10)) {
              __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v38,v39,0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
            }
          }
          else {
            if *((v38 as i64 + v10) as *mut u8) <= 0xbf {
              __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v38,v39,0);
            }
            v20 = v10;
          }
        }
        else {
          if v38 == core::ptr::null_mut__ {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v38,v39,0);
          }
          v8 = 0x107811141 as *mut ();
          v20 = 1;
        }
      }
      else {
        if v39 <= 1 {
          v20 = 1;
        }
        v8 = 0x107811141 as *mut ();
        if v39 != 0 {
          v8 = v38;
        }
      }
    }
    else {
      v8 = 0x1 as *mut ();
      v20 = 0;
    }
    if (v20 <= v13 && (memcmp(v8,v12,v20) == 0)) {
      v1 = (v12 as i64 + v20) as *mut i64;
      if v13 - v20 != 0x12 { // branch-flip
        v34 = v11;
        v33 = v9;
        if v13 - v20 != 10 {
          /* kuna: unstructured goto to label_100dfcc44 */ panic!("kuna: unstructured goto to label_100dfcc44");
        }
        v14 = *v1 == 0x736e6f707365722f && *(&mut v1[1] as *mut i16) == 0x7365;
      }
      else {
        v14 = (*v1 == 0x736e6f707365722f && v1[1] == 0x61706d6f632f7365) && *(&mut v1[2] as *mut i16) == 0x7463;
      }
    }
    else {
      v14 = 0;
    }
// label_100dfcd40:
    v8 = v38;
    v10 = v39;
    v34 = v11;
    v33 = v9;
    if 2 <= v16 {
// label_100dfcd44:
      (**((*v25 + 0x20) as *mut *mut *const ()))(v25[3],v25[1],v25[2]);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,0x20,8);
      v38 = v8;
      v39 = v10;
      v34 = v11;
      v33 = v9;
    }
// label_100dfcd68:
    (**((v28 + 0x20) as *mut *mut *const ()))(v26,v33,v34);
    (**((v29 + 0x20) as *mut *mut *const ()))(v27,v38,v39);
    if !v14 {
      /* kuna: unstructured goto to label_100dfce3c */ panic!("kuna: unstructured goto to label_100dfce3c");
    }
    if 8 <= v13 {
// label_100dfcda4:
      if *((v12 as i64 + (v13 - 8)) as *mut i64) == 0x746361706d6f632f {
        return 1;
      }
    }
// label_100dfcdc4:
    if *((a0 as i64 + 0xe0) as *mut i64) != 1 {
      return 0;
    }
    if v19 & 1 != 0 {
      /* kuna: unstructured goto to label_100dfcec8 */ panic!("kuna: unstructured goto to label_100dfcec8");
    }
    v5 = *((a0 as i64 + 0xf0) as *mut u64);
    v7[0] = *((a0 as i64 + 0xf8) as *mut i64);
    v7[1] = 0;
    v7[2] = 0;
    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtNtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_client18CompactionMetadataEB19_(&mut v6,&mut v5);
    v11 = CONCAT71(v30,v6);
    if v11 != -2 {
      v9 = __RNvMs0_NtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_clientNtB5_18CompactionMetadata19requests_compaction(&mut v6);
      if v11 > 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v11 << 3,8);
        return v9;
      }
      return v9;
    }
    v11 = *v31;
    v12 = v31;
    if v11 != 1 {
      /* kuna: unstructured goto to label_100dfcefc */ panic!("kuna: unstructured goto to label_100dfcefc");
    }
    v13 = v31[1];
    if ((v13 & 3) - 2 <= 1 || (v13 & 3 == 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x28,8); // return-dupe
      return 0;
    }
    v7[0] = v13 - 1; // return-dupe
    v5 = CONCAT71(v5._1_7_,3);
    __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v7);
  }
  else {
    v13 = 0;
    v19 = 0;
    v12 = 0x1 as *mut i64;
// label_100dfcb74:
    __RNvMNtCs4z3ic4TTpvl_5bytes5bytesNtB2_5Bytes15copy_from_slice(&mut v5,_https___api_openai_com_v1_,0x19);
    __RNvMNtCsfEQ4U5E6tFz_4http3uriNtB2_3Uri11from_shared(&mut v6,&mut v5);
    v2 = v6;
    v17 = v6 as u32;
    v16 = v6 as u32;
    if v6 != 0xff {
      v25 = v31;
      v26 = CONCAT71(v36,v35);
      v27 = v40;
      v28 = v32;
      v10 = v41 as u64;
      v29 = v37;
      if *((a0 as i64 + 0x80) as *mut i64) == 0 {
        v15 = v6 as u32;
        if v34 == 0 {
          /* kuna: unstructured goto to label_100dfcc8c */ panic!("kuna: unstructured goto to label_100dfcc8c");
        }
        __RNvNtNtCsfEQ4U5E6tFz_4http3uri9authority4host(v33,v34);
// label_100dfcc44:
        v14 = 0;
        v11 = v34;
        v9 = v33;
        /* kuna: unstructured goto to label_100dfcd40 */ panic!("kuna: unstructured goto to label_100dfcd40");
      }
      v23 = __RNvNtNtCsfEQ4U5E6tFz_4http3uri9authority4host(*((a0 as i64 + 0x78) as *mut u64),*((a0 as i64 + 0x80) as *mut i64));
      v8 = SUB168(v23,0);
      v11 = v34; // branch-flip
      v9 = v33;
      if v34 != 0 {
        v24 = __RNvNtNtCsfEQ4U5E6tFz_4http3uri9authority4host(v33,v34);
        if ((v8 != core::ptr::null_mut__ && (SUB168(v23,8) == SUB168(v24,8))) && (memcmp(v8,SUB168(v24,0),SUB168(v23,8)) == 0)) {
// label_100dfcc20:
          v16 = v17;
          /* kuna: unstructured goto to label_100dfcc90 */ panic!("kuna: unstructured goto to label_100dfcc90");
        }
      }
      else if v8 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100dfcc20 */ panic!("kuna: unstructured goto to label_100dfcc20");
      }
      v14 = 0;
      v8 = v38;
      v10 = v39;
      if 2 <= v2 {
        /* kuna: unstructured goto to label_100dfcd44 */ panic!("kuna: unstructured goto to label_100dfcd44");
      }
      /* kuna: unstructured goto to label_100dfcd68 */ panic!("kuna: unstructured goto to label_100dfcd68");
    }
// label_100dfce3c:
    if *((a0 as i64 + 0x80) as *mut i64) != 0 {
      v23 = __RNvNtNtCsfEQ4U5E6tFz_4http3uri9authority4host(*((a0 as i64 + 0x78) as *mut u64),*((a0 as i64 + 0x80) as *mut i64));
      if (v13 == 0x1c && ((((*v12 == 0x646e656b6361622f && v12[1] == 0x646f632f6970612d) && v12[2] == 0x6f707365722f7865) && *(&mut v12[3] as *mut i32) == 0x7365736e) && SUB168(v23,8) == 0xb)) {
        v14 = *SUB168(v23,0) == 0x2e74706774616863;
        v4 = *((SUB168(v23,0) as i64 + 3) as *mut i64) == 0x6d6f632e74706774;
        v2 = v19;
        if v14 && v4 {
          v2 = 1;
        }
        if v2 & 1 == 0 {
          return 0;
        }
        if v14 && v4 {
          /* kuna: unstructured goto to label_100dfcda4 */ panic!("kuna: unstructured goto to label_100dfcda4");
        }
        /* kuna: unstructured goto to label_100dfcdc4 */ panic!("kuna: unstructured goto to label_100dfcdc4");
      }
    }
    if v19 & 1 == 0 {
      return 0;
    }
    if *((a0 as i64 + 0xe0) as *mut i64) != 1 {
      return 0;
    }
// label_100dfcec8:
    v5 = *((a0 as i64 + 0xf0) as *mut u64);
    v7[0] = *((a0 as i64 + 0xf8) as *mut i64);
    v7[1] = 0;
    v7[2] = 0;
    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtNtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_client24HostedCompactionMetadataEB19_(&mut v6,&mut v5);
    v11 = CONCAT71(v30,v6);
    if v11 != -2 {
      if v35 != 0x1 { // branch-flip
        v9 = 0;
        if v11 < 1 {
          return 0;
        }
      }
      else if (8 <= v13 && (*((v12 as i64 + (v13 - 8)) as *mut i64) == 0x746361706d6f632f)) {
        v9 = 1;
        if v11 <= 0 {
          return 1;
        }
      }
      else {
        v9 = __RNvMs0_NtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_clientNtB5_18CompactionMetadata19requests_compaction(&mut v6);
        if v11 <= 0 {
          return v9;
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v11 << 3,8);
      return v9;
    }
    v11 = *v31;
    v12 = v31;
    if v11 == 1 {
      v13 = v31[1];
      if ((v13 & 3) - 2 <= 1 || (v13 & 3 == 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x28,8);
        return 0;
      }
      v7[0] = v13 - 1;
      v5 = CONCAT71(v5._1_7_,3);
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v7);
      v31 = v12;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x28,8);
      return 0;
    }
// label_100dfcefc:
    v31 = v12;
    if (v11 != 0 || (v12[2] == 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x28,8);
      return 0;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[1],v12[2],1);
  }
  v31 = v12;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x28,8);
  return 0;
}
