// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::process::StderrLines>::push
// Address: 0x10363d58c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCslNuI3ivjBNK_10acp_client7processNtB5_11StderrLines4push(mut a0: *mut u64, mut a1: *mut u8, mut a2: i64) // return-dupe x2
{
  let mut v1: u8; // w26
  let mut v2: i64; // x1
  let mut v3: u64; // stack - 0x78 | stack - 0xa0 | x22 | x23 | x24
  let mut v4: u32; // stack - 0x80 | w8
  let mut v5: u64; // stack - 0xa8 | x22 | x8
  let mut v6: *mut u32; // stack - 0x90 | x8
  let mut v7: u64; // x2
  let mut v8: *mut u8; // x19
  let mut v9: *mut u8; // x1 | x19
  let mut v10: u64; // stack - 0x68 | stack - 0xa8 | x22 | x8
  let mut v11: u64; // x23
  let mut v12: u64; // stack - 0xa0 | x24
  let mut v13: u64; // stack - 0x98
  let mut v14: *mut *const (); // stack - 0x88
  let mut v15: u32; // stack - 0x7c
  let mut v16: u64; // stack - 0x78 | x22
  let mut v17: u8; // stack - 0x70 | w9
  let mut v18: [u8; 7]; // stack - 0x6f
  let mut v19: u64; // stack - 0x68 | x22
  
  if a2 == 0 {
    return;
  }
  v10 = a0[2];
  v9 = a1;
  loop {
    loop {
      v8 = &mut v9[1];
      v1 = *v9;
      v9 = v8;
      if v1 != b'\n' {
        break;
      }
      if (v10 != 0 && (*((a0[1] + v10 + -1) as *mut u8) == b'\r')) {
        v10 -= 1;
        a0[2] = v10;
      }
      __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v4,a0[1],v10);
      v3 = v16;
      __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog13record_stderr(&mut a0[3],v16,CONCAT71(v18,v17));
      if 1 <= CONCAT44(v15,v4) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,CONCAT44(v15,v4),1);
      }
      v10 = 0;
      a0[2] = 0;
      if v8 == &mut a1[a2] {
        return;
      }
    }
    if v10 != 0x10000 { // branch-flip
// label_10363d780:
      if v10 == *a0 {
        /* kuna: unstructured goto to label_10363d78c */ panic!("kuna: unstructured goto to label_10363d78c");
      }
    }
    else {
      v5 = a0[1];
      v12 = 0x10000;
      __RNvXs2_NtNtCs8Mbv00yxnRz_4core3str5lossyNtB5_10Utf8ChunksNtNtNtNtB9_4iter6traits8iterator8Iterator4next(&mut v4,&mut v5);
      if CONCAT44(v15,v4) != 0 { // branch-flip
        loop {
          v10 = v19;
          v3 = CONCAT71(v18,v17);
          __RNvXs2_NtNtCs8Mbv00yxnRz_4core3str5lossyNtB5_10Utf8ChunksNtNtNtNtB9_4iter6traits8iterator8Iterator4next(&mut v4,&mut v5);
          if !(CONCAT44(v15,v4) != 0) {
            break;
          }
        }
        __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v4,v3,v10);
        if v4 & (v17 ^ 1) == 0 {
          v10 = 0;
        }
        v7 = a0[2];
        v11 = v7 - v10;
        if v7 < v10 {
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11,v7,0x1096f1f28);
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
      }
      else {
        v11 = a0[2];
      }
      __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v4,a0[1],v11);
      v6 = &mut v4;
      v14 = __RNvXsb_NtCshxvaOLs88l5_5alloc6borrowINtB5_3CoweENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCslNuI3ivjBNK_10acp_client;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x1093b064d,&mut v6);
      v2 = CONCAT44(v15,v4);
      if (v2 != -1 && (v2 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v2,1);
      }
      v3 = v12;
      v10 = v5;
      __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog13record_stderr(&mut a0[3],v12,v13);
      if v10 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v10,1);
      }
      v7 = a0[2];
      v10 = v7 - v11;
      if v7 < v11 {
        __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11);
      }
      a0[2] = 0;
      if v11 != 0 { // branch-flip
        if v7 == v11 {
// label_10363d77c:
          v10 = 0;
          /* kuna: unstructured goto to label_10363d780 */ panic!("kuna: unstructured goto to label_10363d780");
        }
        memmove(a0[1] as *mut (),((a0[1] as *mut ()) as i64 + v11) as *mut (),v10);
      }
      else if v7 == 0 {
        /* kuna: unstructured goto to label_10363d77c */ panic!("kuna: unstructured goto to label_10363d77c");
      }
      a0[2] = v10;
      if v10 == *a0 {
// label_10363d78c:
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVechE8grow_oneB7_(a0);
      }
    }
    *((a0[1] + v10) as *mut u8) = v1;
    v10 += 1;
    a0[2] = v10;
    if v8 == &mut a1[a2] {
      return;
    }
  }
}
