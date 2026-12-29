// Entry: 141ba4920
// Requested addresses: 141ba4920
// Status: ok

void FUN_141ba4920(undefined8 param_1,longlong param_2,undefined1 *param_3)

{
  undefined1 uVar1;
  
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  uVar1 = func_0x0001414ecd80();
  *param_3 = uVar1;
  return;
}


