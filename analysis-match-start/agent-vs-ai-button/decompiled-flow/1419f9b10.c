// Entry: 1419f9b10
// Requested addresses: 1419f9b10
// Status: ok

undefined8 FUN_1419f9b10(longlong *param_1)

{
  longlong lVar1;
  longlong lVar2;
  
  if ((param_1 != (longlong *)0x0) && ((*(uint *)(param_1 + 1) >> 0xf & 1) == 0)) {
    lVar1 = (**(code **)(*param_1 + 0x160))();
    if (lVar1 != 0) {
      lVar1 = (**(code **)(*param_1 + 0x160))(param_1);
      lVar1 = *(longlong *)(lVar1 + 0x118);
      if (lVar1 != 0) {
        lVar2 = FUN_141b80620();
        if ((*(int *)(lVar2 + 0x38) <= *(int *)(*(longlong *)(lVar1 + 0x10) + 0x38)) &&
           (*(longlong *)
             (*(longlong *)(*(longlong *)(lVar1 + 0x10) + 0x30) +
             (longlong)*(int *)(lVar2 + 0x38) * 8) == lVar2 + 0x30)) {
          return *(undefined8 *)(lVar1 + 0x2c0);
        }
      }
    }
  }
  return 0;
}


