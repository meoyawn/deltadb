// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100014af4

void __RINvCs40CL2fjZNU_5delta17read_record_batchNtNtNtCs82bWklYMk3w_3std2io5stdio9StdinLockEB2_(long *a0,struct_0 *a1)
{
  unsigned char v1; // w10 | w19
  char v2 [16]; // q0 | stack - 0x70 | stack - 0x88
  void *v3; // stack - 0xa0 | stack - 0xd0 | x1 | x19 | x26 | x8
  void *v4; // stack - 0xd0 | x1 | x26 | x8
  unsigned long v5; // stack - 0x78
  long v6; // d0 | stack - 0xe8 | x8
  char v7 [24]; // stack - 0xb8
  unsigned long v8; // x0 | x12 | x26 | x8
  unsigned long v9; // x0
  unsigned long *v10; // x8
  unsigned long v11; // x26 | x8 | x9
  void *v12; // stack - 0xd0 | x1 | x10 | x8 | x9
  long v13; // stack - 0xd8 | x13 | x19 | x8
  void *v14; // stack - 0xa0 | x1 | x19 | x24 | x9
  void *v15; // stack - 0x90 | stack - 0xc0 | x21 | x24 | x25
  void *v16; // stack - 0x90 | stack - 0xc0 | x21 | x22 | x24 | x25
  void *v17; // stack - 0x90 | stack - 0x98 | stack - 0xc0 | stack - 0xc8 | x0 | x21 | x23 | x24 | x25 | x26 | x9
  void *v18; // stack - 0x98 | stack - 0xc8 | x24 | x26 | x9
  void *v19; // stack - 0xc0 | x21 | x25
  void *v20; // stack - 0x90 | stack - 0x98 | stack - 0xc8 | stack - 0xd0 | x1 | x24 | x26 | x8 | x9
  long v21; // x27
  long v22; // q0 | stack - 0xe0 | x8
  long v23; // stack - 0xd8 | x19 | x8
  void *v24; // stack - 0xc8 | x24
  void *v25; // stack - 0xc0 | x21 | x25
  void *v26; // stack - 0x98 | stack - 0xc8 | x24 | x26 | x8 | x9
  void *v27; // stack - 0x90 | stack - 0xc0 | x21 | x24 | x25 | x9
  char v28 [16]; // q0 | stack - 0x70 | stack - 0x88 | w10 | w8 | x21
  char v29 [16]; // q0 | stack - 0x70 | stack - 0x88
  
  v6 = 0;
  v23 = 0;
  v21 = 0;
  v22 = 8;
  while( true ) {
    v12 = a1->field_0x10;
    v20 = a1->field_0x18;
    if (v23) {
      if (v20 == v12) {
label_100014e50:
        v17 = NULL;
label_100014e54:
        *a0 = v6;
        a0[1] = v22;
        a0[2] = v23;
        a0[3] = (long)v17;
        return;
      }
      v13 = 0;
      v8 = v21 + 5;
      while (v12[v13 + a1->field_0x0] != 10) {
        v13 += 1;
        v8 += 2;
        if ((long)v20 - (long)v12 == v13) goto label_100014e50;
      }
      if ((v23 == 0x100) || (0x1000000 < v8)) goto label_100014e50;
    }
    v4 = NULL;
    v24 = (void *)0x1;
    v18 = (void *)0x1;
    v25 = NULL;
    v15 = NULL;
    do {
      v14 = (void *)a1->field_0x0;
      if (v20 <= v12) {
        v26 = a1->field_0x8;
        v27 = NULL;
        v28[0] = a1->field_0x20;
        v3 = v14;
        v8 = __RNvXs5_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_9StdinLockNtB7_4Read8read_buf(&a1[1],&v3);
        a1->field_0x10 = NULL;
        a1->field_0x18 = v27;
        a1->field_0x20 = v28[0];
        if (!v8) {
          v12 = NULL;
          v20 = v27;
          goto label_100014c00;
        }
label_100014ddc:
        v17 = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v8);
        v12 = v4;
        goto label_100014df0;
      }
label_100014c00:
      v8 = (long)v20 - (long)v12;
      if (!v14) goto label_100014ddc;
      if (!v8) {
        if (v15) {
          v12 = &v24[(long)v15];
          v18 = v24;
          goto label_100014ce8;
        }
        v20 = (void *)0xffffffffffffffff;
        v12 = v4;
label_100014d48:
        v4 = v12;
        if (v12) goto label_100014df4;
        goto label_100014dac;
      }
      v11 = 0;
      v14 = &v14[(long)v12];
      do {
        if (v14[v11] == 10) {
          v11 += 1;
          goto label_100014c38;
        }
        v11 += 1;
      } while (v8 != v11);
      v11 = v8;
label_100014c38:
      v19 = &v15[v11];
      if ((void *)0x1000000 < v19) {
        v5 = 0x10;
        v3 = (void *)&v5;
        v26 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10072bd67,&v3);
        v17 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v7);
        v20 = (void *)0xfffffffffffffffe;
        v12 = v4;
        goto label_100014d48;
      }
      v9 = v11 - 1;
      if (v8 <= v9)
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v9,v8,0x10075d390); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      if (v8 < v11) {
        __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11,v8,0x10075d3a8);
        goto label_100014ea0;
      }
      v1 = (unsigned char)v14[v9];
      if ((unsigned long)((long)v4 - (long)v15) < v11) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs40CL2fjZNU_5delta(&v4,v15,v11,1,1);
        v19 = &v25[v11];
        v15 = v25;
        v18 = v24;
      }
      memcpy(&v18[(long)v15],v14,v11);
      v20 = a1->field_0x18;
      v12 = v20;
      if (&a1->field_0x10[v11] <= v20)
        v12 = &a1->field_0x10[v11];
      a1->field_0x10 = v12;
      v15 = v19;
      v25 = v19;
    } while (v1 != 10);
    if (v19) {
      v12 = &v18[(long)v19];
label_100014ce8:
      v20 = v18;
label_100014cec:
      v14 = &v20[1];
      v1 = (unsigned char)*v20;
      if (((0x20 <= v1) && (v1 != 0x7f)) || ((unsigned int)v1 - 9 <= 1 || v1 == 0xd)) goto label_100014d00;
      v17 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta("record contains a raw control character; escape it in the record\'s JSON string",0x4e);
      v12 = v4;
label_100014df0:
      v20 = (void *)0xfffffffffffffffe;
      v4 = v12;
      if (v12) {
label_100014df4:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v12,1);
      }
      goto label_100014dac;
    }
    v15 = NULL;
label_100014d54:
    v20 = v4;
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v5,v18,v15);
    v16 = v15;
    v17 = v18;
    memcpy(&v2,&v28,0x10);
    if (v5 & 1) {
      memcpy(&v28,&v29,0x10);
      memcpy(&v2,&v28,0x10);
      v3 = v20;
      v26 = v18;
      v27 = v15;
      if (v20 != (void *)0xffffffffffffffff) {
label_100014ea0:
        v17 = (void *)__RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCshxvaOLs88l5_5alloc6string13FromUtf8ErrorNtB3_8StdError11ext_contextReECs40CL2fjZNU_5delta(&v3,"record must be UTF-8record contains a raw control character; escape it in the record\'s JSON string",0x14);
        goto label_100014e54;
      }
      *(unsigned long *)v28 = SUB168(*(unsigned __int128 *)v29,0);
      v16 = (void *)*(unsigned long *)v28;
      v17 = v15;
      v20 = v18;
    }
    memcpy(&v28,&v2,0x10);
    if (v20 == (void *)0xffffffffffffffff) goto label_100014e54;
label_100014dac:
    v13 = v23;
    if (v20 == (void *)0xfffffffffffffffe) goto label_100014e54;
    if (v20 == (void *)0xffffffffffffffff) goto label_100014e50;
    if (v23 == v6)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&v6);
    v21 = v21 + (long)v16 * 2 + 3;
    v10 = (unsigned long *)(v22 + v13 * 0x18);
    *v10 = (unsigned long)v20;
    v10[1] = (unsigned long)v17;
    v10[2] = (unsigned long)v16;
    v23 = v13 + 1;
  }
label_100014d00:
  v20 = v14;
  if (v14 == v12) goto label_100014d54;
  goto label_100014cec;
}