// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::scaffold_send
// Address: 0x10192904c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsltTK35yF6pL_14delta_headless13scaffold_send(struct_63 *a0,long a1)
{
  char v1 [16]; // d0 | q0 | stack - 0x100 | stack - 0x208 | stack - 0x20f | stack - 0x217 | stack - 0x2a1 | stack - 0x2a8 | stack - 0x2b0
  char v2; // stack - 0x298 | w21
  long v3; // stack - 0x298 | x23
  long v4; // stack - 0x290 | x26
  long v5; // stack - 0x298 | stack - 0xe0 | x23 | x8
  long v6; // stack - 0x188 | stack - 0x297 | stack - 0x298 | w21 | w8 | w9 | x0 | x23
  unsigned long v7; // x0 | x1 | x21
  char *v8; // x0
  long v9; // d0 | stack - 0x290 | x0 | x26
  char *v10; // d0 | q0 | stack - 0x200 | stack - 0x288
  unsigned long v11; // d1 | q0 | stack - 0x1f8 | stack - 0x280
  unsigned long v12; // d1 | q1 | stack - 0x1f0 | stack - 0x278
  unsigned long v13; // d0 | q1 | stack - 0x1e8 | stack - 0x270
  unsigned long v14; // d1 | q0 | stack - 0x1e0 | stack - 0x268
  unsigned long v15; // q1 | stack - 0x1d8 | stack - 0x260
  unsigned long v16; // d0 | stack - 0x1d0 | stack - 0x258
  unsigned long v17; // d0 | q0 | stack - 0x1c8 | stack - 0x250
  unsigned long v18; // d0 | q0 | stack - 0x1c0 | stack - 0x248
  unsigned long v19; // d1 | q0 | stack - 0x1b8 | stack - 0x240
  unsigned long v20; // d1 | q1 | stack - 0x1b0 | stack - 0x238
  unsigned long v21; // d0 | q1 | stack - 0x1a8 | stack - 0x230
  unsigned long v22; // d0 | q0 | stack - 0x1a0 | stack - 0x228
  unsigned long v23; // q0 | stack - 0x198 | stack - 0x220 | x8
  char v24; // stack - 0x218 | w22
  unsigned long v25; // d0 | stack - 0x217 | stack - 0x2b0
  undefined7 v26; // stack - 0x20f | stack - 0x2a8
  char v27; // stack - 0x208 | stack - 0x2a1
  unsigned int v28; // stack - 0x207 | stack - 0x2a0 | w8
  char *v29; // d0 | stack - 0x200 | stack - 0x288
  unsigned long v30; // q0 | stack - 0x1f8 | stack - 0x280
  unsigned long v31; // d1 | stack - 0x1f0 | stack - 0x278
  unsigned long v32; // q1 | stack - 0x1e8 | stack - 0x270
  unsigned long v33; // d0 | d1 | stack - 0x1e0 | stack - 0x268
  unsigned long v34; // q0 | q1 | stack - 0x1d8 | stack - 0x260
  unsigned long v35; // d0 | d1 | stack - 0x1d0 | stack - 0x258
  unsigned long v36; // q0 | q1 | stack - 0x1c8 | stack - 0x250
  unsigned long v37; // d0 | d2 | stack - 0x1c0 | stack - 0x248
  unsigned long v38; // q0 | q2 | stack - 0x1b8 | stack - 0x240
  unsigned long v39; // d1 | d3 | stack - 0x1b0 | stack - 0x238
  unsigned long v40; // q1 | q3 | stack - 0x1a8 | stack - 0x230
  unsigned long v41; // d0 | d2 | stack - 0x1a0 | stack - 0x228
  unsigned long v42; // q0 | q2 | stack - 0x198 | stack - 0x220
  unsigned int v43; // stack - 0x188 | stack - 0x297 | w8 | w9
  undefined3 v44; // stack - 0x184
  long v45; // d0 | stack - 0x180 | stack - 0x290
  char *v46; // q0 | stack - 0x178 | stack - 0x288
  unsigned long v47; // d1 | stack - 0x170 | stack - 0x280
  unsigned long v48; // q1 | stack - 0x168 | stack - 0x278
  unsigned long v49; // d0 | stack - 0x160 | stack - 0x270
  unsigned long v50; // q0 | stack - 0x158 | stack - 0x268
  char v51 [16]; // d1 | q1 | stack - 0x150 | stack - 0x258 | stack - 0x260
  unsigned long v52; // d0 | stack - 0x140 | stack - 0x250
  unsigned long v53; // q0 | stack - 0x138 | stack - 0x248
  unsigned long v54; // d1 | stack - 0x130 | stack - 0x240
  unsigned long v55; // q1 | stack - 0x128 | stack - 0x238
  unsigned long v56; // d0 | stack - 0x120 | stack - 0x230
  unsigned long v57; // q0 | stack - 0x118 | stack - 0x228
  unsigned long v58; // stack - 0x110 | stack - 0x220 | x8 | x9
  unsigned int v59; // stack - 0x207 | stack - 0x2a0 | stack - 0xf0 | w8
  long v60; // d0 | stack - 0x180 | stack - 0xd8
  char *v61; // q0 | stack - 0x178 | stack - 0xd0
  unsigned long v62; // d1 | stack - 0x170 | stack - 0xc8
  unsigned long v63; // q1 | stack - 0x168 | stack - 0xc0
  unsigned long v64; // d0 | stack - 0x160 | stack - 0xb8
  unsigned long v65; // q0 | stack - 0x158 | stack - 0xb0
  unsigned long v66; // d1 | stack - 0x150 | stack - 0xa8
  unsigned long v67; // q1 | stack - 0x148 | stack - 0xa0
  unsigned long v68; // d0 | stack - 0x140 | stack - 0x98
  unsigned long v69; // q0 | stack - 0x138 | stack - 0x90
  unsigned long v70; // d1 | stack - 0x130 | stack - 0x88
  unsigned long v71; // q1 | stack - 0x128 | stack - 0x80
  unsigned long v72; // d0 | stack - 0x120 | stack - 0x78
  unsigned long v73; // q0 | stack - 0x118 | stack - 0x70
  unsigned long v74; // stack - 0x110 | stack - 0x68 | x9
  
  v6 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
  v9 = v6;
  v10 = "\n\nfailed to begin assistant message (no model actor)failed to create insert anchor://the thread has no trailing user messages to sendassertion failed: k <= self.len()fragment indexes require parent trackingdestination and source slices have different lengths";
  v11 = 2;
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEENCINvMsF_BR_NtBR_6Thread4editReATB23_B3f_Ej1_E0ECsltTK35yF6pL_14delta_headless(&v5,a1 + 0x10,&v6);
  if (v5)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v5 << 4,8);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread23begin_assistant_message(&v6,a1);
  if (v24 != '\x02') { // branch-flip
    v3 = v6;
    v58 = v23;
    v52 = v17;
    v53 = v18;
    v54 = v19;
    v55 = v20;
    v56 = v21;
    v57 = v22;
    v45 = v9;
    v46 = v10;
    v47 = v11;
    v48 = v12;
    *(unsigned long *)&v51[8] = v16;
    *(unsigned long *)v51 = v15;
    v49 = v13;
    v50 = v14;
    v59 = v28;
    memcpy(&v1[8],&v26,7);
    *(unsigned long *)v1 = v25;
    v1[0xf] = v27;
    v7 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
    v6 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
    v9 = v6;
    v10 = "\n\nfailed to begin assistant message (no model actor)failed to create insert anchor://the thread has no trailing user messages to sendassertion failed: k <= self.len()fragment indexes require parent trackingdestination and source slices have different lengths";
    v11 = 2;
    __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEENCINvMsF_BR_NtBR_6Thread4editReATB23_B3f_Ej1_E0ECsltTK35yF6pL_14delta_headless(&v5,a1 + 0x10,&v6);
    if (v5)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v5 << 4,8);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13create_anchor(&v6,a1,v7,1);
    v2 = (char)v6;
    if ((char)v6 != '\xff') {
      v4 = v9;
      v44 = (undefined3)((unsigned long)v6 >> 0x28);
      v37 = v18;
      v38 = v19;
      v39 = v20;
      v40 = v21;
      v41 = v22;
      v42 = v23;
      v29 = v10;
      v30 = v11;
      v31 = v12;
      v32 = v13;
      v33 = v14;
      v34 = v15;
      v35 = v16;
      v36 = v17;
      v68 = v52;
      v69 = v53;
      v70 = v54;
      v71 = v55;
      v72 = v56;
      v73 = v57;
      v5 = v3;
      v74 = v58;
      v60 = v45;
      v61 = v46;
      v62 = v47;
      v63 = v48;
      v64 = v49;
      v65 = v50;
      v66 = *(unsigned long *)v51;
      v67 = *(unsigned long *)&v51[8];
      v43 = *(unsigned int *)((char *)&v6 + 1);
      v7 = __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread20begin_own_generation(a1,&v5,&v6);
      a0->field_0xe0 = v52;
      a0->field_0xe8 = v53;
      a0->field_0xf0 = v54;
      a0->field_0xf8 = v55;
      a0->field_0x100 = v56;
      a0->field_0x108 = v57;
      *(unsigned int *)&a0->field_0x81[0x10] = v59;
      a0->field_0xa0 = v45;
      a0->field_0xa8 = v46;
      a0->field_0xb0 = v47;
      a0->field_0xb8 = v48;
      a0->field_0xc0 = v49;
      a0->field_0xc8 = v50;
      a0->field_0xd0 = *(unsigned long *)v51;
      a0->field_0xd8 = *(unsigned long *)&v51[8];
      *(unsigned long *)a0->field_0x81 = *(unsigned long *)v1;
      *(unsigned long *)&a0->field_0x81[8] = *(unsigned long *)&v1[8];
      *(char *)&a0->field_0x0 = v2;
      ((unsigned int *)&a0->field_0x0)[1] = CONCAT31(v44,((char *)&v43)[3]);
      *(unsigned int *)((long)&a0->field_0x0 + 1) = v43;
      a0->field_0x8 = v4;
      a0->field_0x10 = v29;
      a0->field_0x18 = v30;
      a0->field_0x20 = v31;
      a0->field_0x28 = v32;
      a0->field_0x60 = v39;
      a0->field_0x68 = v40;
      a0->field_0x70 = v41;
      a0->field_0x78 = v42;
      a0->field_0x40 = v35;
      a0->field_0x48 = v36;
      a0->field_0x50 = v37;
      a0->field_0x58 = v38;
      a0->field_0x30 = v33;
      a0->field_0x38 = v34;
      a0->field_0x80 = v24;
      a0->field_0x98 = v3;
      a0->field_0x110 = v58;
      a0->field_0x118 = v7;
      return;
    }
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v5);
    v8 = "failed to create insert anchor://the thread has no trailing user messages to sendassertion failed: k <= self.len()fragment indexes require parent trackingdestination and source slices have different lengths";
    v7 = 0x1e;
  }
  else {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v5);
    v8 = "failed to begin assistant message (no model actor)failed to create insert anchor://the thread has no trailing user messages to sendassertion failed: k <= self.len()fragment indexes require parent trackingdestination and source slices have different lengths";
    v7 = 0x32;
  }
  a0->field_0x0 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsltTK35yF6pL_14delta_headless(v8,v7,&v5);
  a0->field_0x80 = '\x02';
  return;
}
