// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::BackgroundTerminalOutputStore>::remove_thread
// Address: 0x103393394; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs4_CsjRfj4QlNGuc_5toolsNtB5_29BackgroundTerminalOutputStore13remove_thread(long *a0,unsigned long a1)
{
  unsigned long *v1; // stack - 0x50 | x21
  unsigned long v2; // x0 | x20
  long v3; // x22
  unsigned char v4; // stack - 0x48 | w8
  
  v3 = *a0;
  if (*(long *)(v3 + 0x10)) { // branch-flip
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
    if (!(dat_109a3e160 & 0x7fffffffffffffff)) goto label_1033933d8;
label_103393438:
    v2 = __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path();
    if (*(char *)(v3 + 0x18)) goto label_1033934ac;
    __RINvMs0_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapTNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCshxvaOLs88l5_5alloc6string6StringENtNtCs15iMtICOo7S_15inline_terminal8emulator21TerminalOutputCaptureNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6retainNCNvMs4_CsjRfj4QlNGuc_5toolsNtB46_29BackgroundTerminalOutputStore13remove_thread0EB46_(v3 + 0x20,a1);
    if (!(int)v2) {
      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(unsigned long *)(v3 + 0x10)); // return-dupe, tail-call
      return;
    }
  }
  else {
    __RINvMNtNtNtCs82bWklYMk3w_3std3sys4sync8once_boxINtB3_7OnceBoxNtNtNtNtNtB7_3pal4unix4sync5mutex5MutexE10initializeNCNvMNtNtB5_5mutex7pthreadNtB1S_5Mutex3get0ECsjRfj4QlNGuc_5tools(v3 + 0x10);
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
    if (dat_109a3e160 & 0x7fffffffffffffff) goto label_103393438;
label_1033933d8:
    if (*(char *)(v3 + 0x18)) {
      v4 = 0;
      while( true ) {
        v1 = (unsigned long *)(v3 + 0x10);
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e8f35d,0x2b,&v1,0x10969b080,0x10969b190);
label_1033934ac:
        v4 = (unsigned char)v2 ^ 1;
      }
    }
    __RINvMs0_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapTNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCshxvaOLs88l5_5alloc6string6StringENtNtCs15iMtICOo7S_15inline_terminal8emulator21TerminalOutputCaptureNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6retainNCNvMs4_CsjRfj4QlNGuc_5toolsNtB46_29BackgroundTerminalOutputStore13remove_thread0EB46_(v3 + 0x20,a1);
  }
  if (dat_109a3e160 & 0x7fffffffffffffff) {
    if (!(__RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1))
      *(char *)(v3 + 0x18) = 1;
  }
  __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(unsigned long *)(v3 + 0x10));
  return;
}
