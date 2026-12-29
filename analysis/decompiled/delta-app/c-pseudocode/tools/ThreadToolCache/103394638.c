// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::ThreadToolCache>::capture_tool_output
// Address: 0x103394638; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs5_CsjRfj4QlNGuc_5toolsNtB5_15ThreadToolCache19capture_tool_output(unsigned long *a0,void *a1,struct_123 *a2,unsigned long a3)
{
  char v1 [16]; // q2 | stack - 0x88 | stack - 0x90 | x1:x0
  long *v2; // stack - 0xf0 | x22
  unsigned long v3; // d0 | stack - 0x140 | stack - 0x180 | x8
  unsigned long v4; // d0 | stack - 0x140
  unsigned long v5; // d0 | d1 | stack - 0x180 | stack - 0xa0
  long *v6; // q0 | q1 | stack - 0x178 | stack - 0x98 | stack - 0xf0 | x0 | x8
  long *v7; // stack - 0x98 | stack - 0xf0 | x0 | x22 | x8
  long *v8; // stack - 0x100 | stack - 0xf0 | x22
  unsigned long v9; // q1 | stack - 0x128 | stack - 0x168
  char v10 [8]; // stack - 0xb8
  long v11; // tmp_ldxn | x0 | x22 | x23 | x8
  unsigned long v12; // x0
  unsigned long *v13; // x0 | x26
  long v14; // stack - 0xe8 | tmp_ldxn | x1 | x22 | x23 | x25 | x8
  unsigned long v15; // q0 | x2
  char v16; // w21
  long v17; // x23
  long v18; // x24
  long *v19; // q0 | stack - 0x138 | stack - 0x178
  long v20; // d1 | stack - 0x130 | stack - 0x170 | x8
  char v21 [16]; // q0 | stack - 0x120 | stack - 0x160
  char v22 [16]; // q1 | stack - 0x110 | stack - 0x150
  long *v23; // q0 | stack - 0x138
  long v24; // d1 | stack - 0x130
  unsigned long v25; // q1 | stack - 0x128
  char v26 [16]; // q0 | stack - 0x120
  char v27 [16]; // q1 | stack - 0x110
  long v28; // stack - 0xe8 | stack - 0xf8 | x23
  long v29; // stack - 0x90 | stack - 0xe8 | x1 | x23 | x9
  long *v30; // stack - 0xb0 | stack - 0xf0 | x22
  long v31; // stack - 0xa8 | stack - 0xe8 | x23
  long v32; // d1 | stack - 0x170 | stack - 0x90 | stack - 0xe8 | x1 | x9
  unsigned long v33; // q1 | stack - 0x168 | stack - 0x88
  char v34 [16]; // q0 | stack - 0x160 | stack - 0x80
  char v35 [16]; // q1 | stack - 0x150 | stack - 0x70
  
  v18 = ((long *)a1)[2];
  if (*(long *)(v18 + 0x10)) {
    __RNvMs4_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_20ToolOutputProjection17without_retention(a2); // tail-call
    return;
  }
  *(unsigned long *)(v18 + 0x10) = 0xffffffffffffffff;
  if (a2->field_0x0) { // branch-flip
    if (a2->field_0x0 != '\x01') {
      v15 = a2->field_0x10;
      *a0 = a2->field_0x8;
      a0[1] = v15;
      a0[2] = a2->field_0x18;
label_10339493c:
      *(long *)(v18 + 0x10) = *(long *)(v18 + 0x10) + 1;
      return;
    }
    v14 = a2->field_0x8;
    v11 = a2->field_0x10;
    v17 = a2->field_0x18;
    v16 = a2->field_0x1;
    __RNvMs7_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_18ToolOutputArtifact12from_records(&v4,v11,v17);
    if (v17) {
      v13 = (unsigned long *)(v11 + 8);
      do {
        if (v13[-1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v13,v13[-1],1);
        v13 = &v13[3];
        v17 -= 1;
      } while (v17);
    }
    if (!v14) goto label_103394748;
    v14 *= 0x18;
    v15 = 8;
  }
  else {
    v14 = a2->field_0x8;
    v11 = a2->field_0x10;
    v16 = a2->field_0x1;
    __RNvMs7_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_18ToolOutputArtifact9from_text(&v4,v11,a2->field_0x18);
    if (!v14) goto label_103394748;
    v15 = 1;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v14,v15);
label_103394748:
  v3 = v4;
  v19 = v23;
  v20 = v24;
  v9 = v25;
  memcpy(&v21,&v26,0x10);
  memcpy(&v22,&v27,0x10);
  *(unsigned __int128 *)v1 = __RNvMNtCsd3o7nXBhynO_6thread11tool_outputNtB2_16ToolOutputHandle6random();
  v29 = SUB168(*(unsigned __int128 *)v1,8);
  v7 = SUB168(*(unsigned __int128 *)v1,0);
  v14 = *v7;
  *v7 = v14 + 1;
  while( true ) {
    if (v14 <= -1) {
      (*(void *)SoftwareBreakpoint(1,0x103394978))(); // jump-as-call, return-dupe
      return;
    }
    v5 &= 0xffffffffffffff00;
    v6 = v7;
    v32 = v29;
    if (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsjRfj4QlNGuc_5tools18ToolOutputCacheKeyTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsd3o7nXBhynO_6thread11tool_output18ToolOutputArtifactENtB25_16ToolOutputOriginEE12get_index_ofBO_EBQ_(v18 + 0x18,&v5) != 1) {
      if (!(v5 & 1)) {
        v14 = *v6;
        *v6 = v14 + -1;
        LORelease();
        if (v14 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v6);
        }
      }
      v14 = v29;
      v2 = v7;
      v8 = v7;
      v28 = v29;
      v11 = *v7;
      *v7 = v11 + 1;
      if (0 <= v11) {
        __RNvMs7_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_18ToolOutputArtifact12initial_page(&v7,&v3,v7,v29,(unsigned char)v16);
        if (((int)v20 - (unsigned int)(v20 != 0) == 1) || (v12 = __RNvMs7_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_18ToolOutputArtifact8byte_len(&v3), *(unsigned long *)(v18 + 0x68) < v12)) {
          __RNvMs4_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_20ToolOutputProjection20from_unretained_page(a0,&v7);
          v14 = *v2;
          *v2 = v14 + -1;
          LORelease();
          if (v14 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v8);
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsjRfj4QlNGuc_5tools(&v9);
          if (v3)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v3 << 3,8);
          goto label_10339493c;
        }
        v30 = v2;
        v31 = v14;
        v10[0] = 0;
        v5 = v3;
        v6 = v19;
        v32 = v20;
        v33 = v9;
        memcpy(&v34,&v21,0x10);
        memcpy(&v35,&v22,0x10);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v13 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
        if (v13) {
          *(unsigned long *)&v1[8] = v33;
          *(unsigned long *)v1 = v32;
          *v13 = 1;
          v13[1] = 1;
          v13[2] = v5;
          v13[3] = (unsigned long)v6;
          *(char (*)[16])&v13[4] = *(unsigned __int128 *)v1;
          *(char (*)[16])&v13[6] = *(unsigned __int128 *)v34;
          *(char (*)[16])&v13[8] = *(unsigned __int128 *)v35;
          __RNvMs7_CsjRfj4QlNGuc_5toolsNtB5_15ToolOutputCache6insert(v18 + 0x18,v10,v13,a3);
          __RNvMs4_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_20ToolOutputProjection18from_retained_page(a0,&v7);
          goto label_10339493c;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
      }
      (*(void *)SoftwareBreakpoint(1,0x103394978))();
      return;
    }
    if (!(v5 & 1)) {
      v14 = *v6;
      *v6 = v14 + -1;
      LORelease();
      if (v14 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v6);
      }
    }
    v14 = *v7;
    *v7 = v14 + -1;
    LORelease();
    if (v14 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v7);
    }
    *(unsigned __int128 *)v1 = __RNvMNtCsd3o7nXBhynO_6thread11tool_outputNtB2_16ToolOutputHandle6random();
    v29 = SUB168(*(unsigned __int128 *)v1,8);
    v7 = SUB168(*(unsigned __int128 *)v1,0);
    v14 = *v7;
    *v7 = v14 + 1;
  }
}
