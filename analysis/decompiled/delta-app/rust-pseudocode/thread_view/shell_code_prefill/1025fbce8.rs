// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::shell_code_prefill
// Address: 0x1025fbce8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view18shell_code_prefill(mut a0: *mut u64, mut a1: *mut u8, mut a2: *mut u8) // return-dupe x3
{
  let mut v1: u8; // w8
  let mut v2: u8; // w10
  let mut v3: u8; // w12 | w9
  let mut v4: u32; // w12
  let mut v5: bool; // cy | tmpcy | tmpzr | w10 | w11 | w12 | zr
  let mut v6: *mut u8; // d0 | stack - 0x80 | x1
  let mut v7: *mut u8; // sp | stack - 0x68 | x8 | x9
  let mut v8: i64; // x0
  let mut v9: *mut (); // x0 | x23
  let mut v10: u32; // w10 | w12 | w8
  let mut v11: *mut u8; // x8
  let mut v12: *mut u8; // x1 | x20 | x22 | x8 | x9
  let mut v13: *mut u8; // stack - 0x68 | x1 | x11 | x2 | x20 | x21 | x8 | x9
  let mut v14: *mut u8; // stack - 0x68 | x11 | x2 | x21 | x24 | x26 | x9
  let mut v15: i64; // stack - 0x58 | x22
  let mut v16: u64; // x1 | x23
  let mut v17: *mut u8; // x24 | x26
  let mut v18: [u8; 16]; // x1:x0
  let mut v19: i64; // q0 | stack - 0x78
  let mut v20: i64; // stack - 0x70 | x8
  let mut v21: *mut *const (); // stack - 0x60 | x8
  let mut v22: i64; // stack - 0x58 | x1 | x22
  
  v13 = a1;
  loop {
    if v13 == &mut a1[a2 as i64] {
      /* kuna: unstructured goto to label_1025fbdc8 */ panic!("kuna: unstructured goto to label_1025fbdc8");
    }
    v14 = &mut v13[1];
    v10 = *v13 as u32;
    if (*v13 as u8) <= 0xff {
      if 0xe0 <= v10 { // branch-flip
        v4 = v13[2] & 0x3f | (v13[1] & 0x3f) << 6;
        if 0xf0 <= v10 { // branch-flip
          v14 = &mut v13[4];
          v10 = v13[3] & 0x3f | v4 << 6 | (v10 & 7) << 0x12;
        }
        else {
          v14 = &mut v13[3];
          v10 = v4 | (v10 & 0x1f) << 0xc;
        }
      }
      else {
        v14 = &mut v13[2];
        v10 = v13[1] & 0x3f | (v10 & 0x1f) << 6;
      }
    }
    v5 = v10 != 10;
    if 0x20 <= v10 {
      v5 = v10 - 0x7f <= 0x20;
    }
    v13 = v14;
    if !(!v5) {
      break;
    }
  }
// label_1025fbe2c:
  *a0 = 0xffffffffffffffff;
  return;
  loop {
    v14 = &mut a1[&mut v13[-1] as i64];
    v1 = *v14;
    v10 = (v1 as u8) as u32;
    if v1 as u8 <= -1 {
      v14 = &mut a1[&mut v13[-2] as i64];
      v2 = *v14;
      if -0x40 <= v2 as u8 { // branch-flip
        v10 = (v2 as u8) as i32 & 0x1f;
      }
      else {
        v14 = &mut a1[&mut v13[-3] as i64];
        v3 = *v14;
        if 0xc0 <= (v3 as u8) { // branch-flip
          v10 = (v3 as u8) as i32 & 0xf;
        }
        else {
          v14 = &mut a1[&mut v13[-4] as i64];
          v10 = v3 & 0x3f | (*v14 & 7) << 6;
        }
        v10 = v2 & 0x3f | v10 << 6;
      }
      v10 = (v1 as u8) as i32 & 0x3f | v10 << 6;
    }
    a2 = &mut v14[-(a1 as i64)];
    if v10 != 10 {
      break;
    }
// label_1025fbdc8:
    v13 = a2;
    if v13 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1025fbe2c */ panic!("kuna: unstructured goto to label_1025fbe2c");
    }
  }
  if 0x10 <= v13 { // branch-flip
    if __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(10,a1,v13) != 1 {
      /* kuna: unstructured goto to label_1025fc044 */ panic!("kuna: unstructured goto to label_1025fc044");
    }
// label_1025fbe90:
    if (v13 as i64) < 0 {
      /* kuna: unstructured goto to label_1025fc048 */ panic!("kuna: unstructured goto to label_1025fc048");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = 1;
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v13,1);
    if v8 != 0 {
      v15 = 0;
      v14 = core::ptr::null_mut__;
      v21 = v8 as *mut *const ();
      v22 = 0;
      v7 = v13 as *mut *mut u8;
      v17 = v14;
      loop {
        loop {
          loop {
            if 0x10 <= ((v13 as i64 - v14 as i64) as u64) { // branch-flip
              v18 = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x27,&mut a1[v14 as i64],v13 as i64 - v14 as i64);
              v16 = SUB168(v18,8);
              if SUB168(v18,0) != 1 {
                /* kuna: unstructured goto to label_1025fc058 */ panic!("kuna: unstructured goto to label_1025fc058");
              }
            }
            else {
              v16 = 0;
              if v13 == v14 {
                /* kuna: unstructured goto to label_1025fc058 */ panic!("kuna: unstructured goto to label_1025fc058");
              }
              while a1[&mut v14[v16] as i64] != 0x27 {
                v16 += 1;
                if v13 as i64 - v14 as i64 == v16 {
                  /* kuna: unstructured goto to label_1025fc058 */ panic!("kuna: unstructured goto to label_1025fc058");
                }
              }
            }
            v12 = &mut v14[v16];
            v14 = &mut v12[1];
            if (v12 < v13 && (a1[v12 as i64] == 0x27)) {
              break;
            }
            if v13 < v14 {
              /* kuna: unstructured goto to label_1025fc058 */ panic!("kuna: unstructured goto to label_1025fc058");
            }
          }
          v16 = v12 as i64 - v17 as i64;
          if ((v7 as i64 - v15) as u64) < v16 {
            break;
          }
          if v12 == v17 {
            /* kuna: unstructured goto to label_1025fbf88 */ panic!("kuna: unstructured goto to label_1025fbf88");
          }
// label_1025fbfe8:
          memcpy((v21 as i64 + v15) as *mut (),&mut a1[v17 as i64],v16);
          v22 = v15 + v16;
          if 4 > ((v7 as i64 - v22) as u64) {
            /* kuna: unstructured goto to label_1025fc014 */ panic!("kuna: unstructured goto to label_1025fc014");
          }
// label_1025fbfa0:
          *((v21 as i64 + v22) as *mut u32) = 0x27275c27;
          v15 = v22 + 4;
          v22 = v15;
          v17 = v14;
          if v13 < v14 {
            /* kuna: unstructured goto to label_1025fc05c */ panic!("kuna: unstructured goto to label_1025fc05c");
          }
        }
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v7,v15,v12 as i64 - v17 as i64,1,1);
        v15 = v22;
        if v12 != v17 {
          /* kuna: unstructured goto to label_1025fbfe8 */ panic!("kuna: unstructured goto to label_1025fbfe8");
        }
// label_1025fbf88:
        v22 = v15 + v16;
        if ((v7 as i64 - v22) as u64) > 3 {
          /* kuna: unstructured goto to label_1025fbfa0 */ panic!("kuna: unstructured goto to label_1025fbfa0");
        }
// label_1025fc014:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v7,v22,4,1,1);
        *((v21 as i64 + v22) as *mut u32) = 0x27275c27;
        v15 = v22 + 4;
        v22 = v15;
        v17 = v14;
        if !(v14 <= v13) {
          break;
        }
      }
      /* kuna: unstructured goto to label_1025fc05c */ panic!("kuna: unstructured goto to label_1025fc05c");
    }
  }
  else {
    v12 = a1;
    v14 = v13;
    loop {
      v11 = &mut v12[1];
      if *v12 == 10 {
        /* kuna: unstructured goto to label_1025fbe90 */ panic!("kuna: unstructured goto to label_1025fbe90");
      }
      v14 = &mut v14[-1];
      v12 = v11;
      if !(v14 != core::ptr::null_mut__) {
        break;
      }
    }
// label_1025fc044:
    if 0 <= (v13 as i64) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = 1;
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v13,1) as *mut ();
      if v9 != core::ptr::null_mut__ {
        memcpy(v9,a1,v13 as u64);
        *a0 = v13 as u64;
        a0[1] = v9 as u64;
        a0[2] = v13 as u64;
        return;
      }
    }
    else {
// label_1025fc048:
      v15 = 0;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v15,v13);
// label_1025fc058:
  v14 = v17;
// label_1025fc05c:
  v16 = v13 as i64 - v14 as i64;
  if ((v7 as i64 - v15) as u64) < v16 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v7,v15,v13 as i64 - v14 as i64,1,1);
    v15 = v22;
  }
  if v13 != v14 {
    memcpy((v21 as i64 + v15) as *mut (),&mut a1[v14 as i64],v16);
  }
  v20 = v15 + v16;
  v6 = v7 as *mut u8;
  v19 = v21 as i64;
  v21 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v7 = &mut v6;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x1093977cc,&mut v7);
  if v6 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v6,1);
    return;
  }
  return;
}
