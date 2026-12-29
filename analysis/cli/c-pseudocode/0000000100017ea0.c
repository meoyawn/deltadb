// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100017ea0

void __RNvCs40CL2fjZNU_5delta17parent_process_id(struct_1 *a0) // return-dupe x2
{
  long v1; // stack - 0x158 | x8
  unsigned int v2 [12]; // stack - 0x60 | w20
  char v3 [112]; // stack - 0xd0
  char v4 [56]; // stack - 0x110
  long *v5 [4]; // stack - 0x130 | x8
  unsigned long v6; // x0 | x20
  long v7; // tmp_ldxn | x0 | x8
  unsigned int v8; // w8
  unsigned long v9; // stack - 0x150
  int v10; // stack - 0xd8 | w8
  
  v6 = __RNvNtCs82bWklYMk3w_3std7process2id();
  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System3new(&v1);
  v2[0] = (unsigned int)v6;
  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System17refresh_processes(&v1,v2,1,1);
  v7 = __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System7process(&v1,v6);
  if ((v7) && (*(int *)(v7 + 0x90) == 1)) {
    v8 = 0;
    a0->field_0x4 = *(unsigned int *)(v7 + 0x94);
  }
  else {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v2);
    a0->field_0x8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs40CL2fjZNU_5delta("could not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0x3e,v2);
    v8 = 1;
  }
  a0->field_0x0 = v8;
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3PidNtBR_7ProcessEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v3);
  if (v10 != -2) { // branch-flip
    __RNvXs_NtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple5macos6systemNtB4_20ProcessorCpuLoadInfoNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v4);
    v7 = *v5[0];
    *v5[0] = v7 + -1;
    LORelease();
  }
  else {
    v7 = *v5[0];
    *v5[0] = v7 + -1;
    LORelease();
  }
  if (v7 != 1) { // branch-flip
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&v1);
    if (!v1)
      return;
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple3cpu7CpuDataE9drop_slowBO_(v5);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&v1);
    if (!v1)
      return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v1 * 0x60,8);
  return;
}