// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x10064d840

unsigned long __RNCNvCs40CL2fjZNU_5delta16exchange_requests2_0B3_(unsigned long a0,unsigned long a1,long *a2)
{
  long v1; // stack - 0x28 | x8
  unsigned long v2; // x0 | x20
  unsigned long v3; // x9
  
  v2 = __RNvCs40CL2fjZNU_5delta17unexpected_result();
  if (*a2 != 1) { // branch-flip
    if ((!*a2) && (a2[2]))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],a2[2],1);
  }
  else {
    v3 = a2[1] & 3;
    if (2 <= v3 - 2 && v3) {
      v1 = a2[1] - 1;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v1);
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,0x28,8);
  return v2;
}