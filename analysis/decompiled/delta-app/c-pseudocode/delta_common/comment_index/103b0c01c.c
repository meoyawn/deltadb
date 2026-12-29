// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::comment_index::CommentIndex>::new_with_agent_comment_replies_inline
// Address: 0x103b0c01c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs4_NtCs5yj3heXl1W2_12delta_common13comment_indexNtB5_12CommentIndex37new_with_agent_comment_replies_inline(struct_52 *a0,char a1,unsigned long *a2)
{
  char v1 [16]; // q0 | q2 | ram 0x1097657a0 | stack - 0x80
  char (*v2)[16]; // stack - 0x90 | x0 | x21 | x8
  char (*v3)[16]; // x0 | x24
  char (*v4)[16]; // x0 | x23
  char (*v5)[16]; // x0 | x26
  char (*v6)[16]; // x0 | x25
  char (*v7)[16]; // x0 | x27
  char (*v8)[16]; // x0 | x28
  char (*v9)[16]; // x0 | x21
  char (*v10)[16]; // x0 | x20
  char (*v11)[16]; // x0 | x22
  struct_16 *v12; // x0
  char v13 [16]; // d0 | q0 | q1 | ram 0x106fe71f0 | stack - 0x90
  char v14 [16]; // d0 | q0 | q1 | q2 | ram 0x109765790 | stack - 0x70
  char v15 [16]; // d0 | q0
  char v16 [16]; // d0 | q0
  char v17 [16]; // d0 | q0
  char v18 [16]; // d0 | q0
  unsigned long v19; // q0
  char v20 [16]; // d1 | q1
  char v21 [16]; // d1 | q1
  char v22 [16]; // d1 | q1
  char v23 [16]; // d1 | q1
  unsigned long v24; // d1
  unsigned long v25; // q1
  unsigned long v26; // d1 | stack - 0x80
  unsigned long v27; // q1 | stack - 0x78
  unsigned long v28; // d0 | stack - 0x70
  unsigned long v29; // q0 | stack - 0x68
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x8c0,8);
  if (v2) { // branch-flip
    *(unsigned long *)&v13[8] = 1;
    *(unsigned long *)v13 = 1;
    *v2 = *(unsigned __int128 *)v13;
    *(unsigned long *)v2[1] = 1;
    *(unsigned long *)&v2[0x8b][8] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe30,8);
    memcpy(&v13,&dat_106fe71f0,0x10);
    if (v3) {
      *(unsigned long *)&v14[8] = 1;
      *(unsigned long *)v14 = 1;
      *v3 = *(unsigned __int128 *)v14;
      v3[1] = dat_106fe71f0;
      *(unsigned int *)v3[2] = 0;
      *(unsigned int *)&v3[0x32][8] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
      v1 = dat_1097657a0;
      memcpy(&v14,&dat_109765790,0x10);
      if (!v4) goto label_103b0c32c;
      *(unsigned long *)&v15[8] = 1;
      *(unsigned long *)v15 = 1;
      *v4 = *(unsigned __int128 *)v15;
      v4[1] = *(unsigned __int128 *)v14;
      v4[2] = v1;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v5 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x530,8);
      if (!v5) {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x530); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *(unsigned long *)&v20[8] = 1;
      *(unsigned long *)v20 = 1;
      *v5 = *(unsigned __int128 *)v20;
      v5[1] = *(unsigned __int128 *)v13;
      *(unsigned int *)v5[2] = 0;
      *(unsigned int *)&v5[0x32][8] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
      if (v6) { // branch-flip
        *(unsigned long *)&v21[8] = 1;
        *(unsigned long *)v21 = 1;
        *v6 = *(unsigned __int128 *)v21;
        v6[1] = *(unsigned __int128 *)v14;
        v6[2] = v1;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
        if (!v7) goto label_103b0c32c;
        *(unsigned long *)&v22[8] = 1;
        *(unsigned long *)v22 = 1;
        *v7 = *(unsigned __int128 *)v22;
        v7[1] = *(unsigned __int128 *)v14;
        v7[2] = v1;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v8 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
        if (!v8) goto label_103b0c32c;
        *(unsigned long *)&v23[8] = 1;
        *(unsigned long *)v23 = 1;
        *v8 = *(unsigned __int128 *)v23;
        v8[1] = *(unsigned __int128 *)v14;
        v8[2] = v1;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v9 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
        if (v9) {
          *(unsigned long *)&v16[8] = 1;
          *(unsigned long *)v16 = 1;
          *v9 = *(unsigned __int128 *)v16;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v10 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
          if (v10) {
            *(unsigned long *)&v17[8] = 1;
            *(unsigned long *)v17 = 1;
            *v10 = *(unsigned __int128 *)v17;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v11 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
            if (v11) {
              *(unsigned long *)&v18[8] = 1;
              *(unsigned long *)v18 = 1;
              *v11 = *(unsigned __int128 *)v18;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v12 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
              if (v12) {
                v12->field_0x0 = 1;
                v12->field_0x8 = 1;
                a0->field_0xbd0 = v3;
                a0->field_0xbd8 = 0;
                a0->field_0xbf0 = 0;
                a0->field_0xc00 = v5;
                a0->field_0xc08 = 0;
                a0->field_0xc20 = 0;
                a0->field_0xd08 = 0;
                a0->field_0xcf8 = 0;
                a0->field_0xd00 = 0;
                a0->field_0x0 = 0;
                a0->field_0x8 = 0;
                a0->field_0x10 = 2;
                a0->field_0xa0 = 2;
                a0->field_0x130 = 0xffffffffffffffff;
                a0->field_0x1c0 = 0;
                a0->field_0x1c8 = 8;
                a0->field_0x1d0 = dat_106fe71c0;
                a0->field_0x1d8 = dat_106fe71c8;
                a0->field_0x850 = 2;
                a0->field_0x860 = 0xff;
                a0->field_0x9f8 = 0xff;
                a0->field_0xba8 = v2;
                v26 = SUB168(v1,0);
                v27 = SUB168(v1,8);
                v28 = SUB168(*(unsigned __int128 *)v14,0);
                v29 = SUB168(*(unsigned __int128 *)v14,8);
                a0->field_0xbb0 = v28;
                a0->field_0xbb8 = v29;
                a0->field_0xbc0 = v26;
                a0->field_0xbc8 = v27;
                a0->field_0xbf8 = v4;
                a0->field_0xc28 = v28;
                a0->field_0xc30 = v29;
                a0->field_0xc38 = v26;
                a0->field_0xc40 = v27;
                a0->field_0xc48 = v28;
                a0->field_0xc50 = v29;
                a0->field_0xc58 = v26;
                a0->field_0xc60 = v27;
                a0->field_0xc68 = v28;
                a0->field_0xc70 = v29;
                a0->field_0xc78 = v26;
                a0->field_0xc80 = v27;
                a0->field_0xc88 = v28;
                a0->field_0xc90 = v29;
                a0->field_0xc98 = v26;
                a0->field_0xca0 = v27;
                a0->field_0xca8 = v6;
                a0->field_0xcb0 = v7;
                a0->field_0xcb8 = v8;
                a0->field_0xcc0 = v9;
                a0->field_0xcc8 = 0;
                a0->field_0xcd0 = v10;
                a0->field_0xcd8 = 0;
                a0->field_0xce0 = v11;
                a0->field_0xce8 = 0;
                a0->field_0xcf0 = (unsigned long *)v12;
                a0->field_0xd30 = a1;
                v24 = *a2;
                v25 = a2[1];
                v19 = a2[3];
                a0->field_0xd20 = a2[2];
                a0->field_0xd28 = v19;
                a0->field_0xd10 = v24;
                a0->field_0xd18 = v25;
                return;
              }
            }
          }
        }
      }
      else {
label_103b0c32c:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x8c0); // crossjump-dupe
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x8c0);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xe30);
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x530);
}
