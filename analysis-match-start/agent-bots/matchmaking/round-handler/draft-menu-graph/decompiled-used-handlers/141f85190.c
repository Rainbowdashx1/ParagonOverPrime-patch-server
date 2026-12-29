// Entry: 141f85190
// Requested addresses: 141f85190
// Status: ok

void FUN_141f85190(undefined8 param_1,longlong param_2)

{
  byte bVar1;
  int iVar2;
  longlong lVar3;
  char acStackX_10 [24];
  
  acStackX_10[0] = '\0';
  bVar1 = **(byte **)(param_2 + 0x20);
  *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
  (**(code **)((ulonglong)bVar1 * 8 + 0x146194490))
            (*(undefined8 *)(param_2 + 0x18),param_2,acStackX_10);
  if (acStackX_10[0] == '\0') {
    if (*(int *)(param_2 + 0x68) != 0) {
      lVar3 = param_2 + 0x40;
      if (*(longlong *)(param_2 + 0x60) != 0) {
        lVar3 = *(longlong *)(param_2 + 0x60);
      }
      iVar2 = *(int *)(lVar3 + -4 + (longlong)*(int *)(param_2 + 0x68) * 4);
      *(int *)(param_2 + 0x68) = *(int *)(param_2 + 0x68) + -1;
      *(longlong *)(param_2 + 0x20) =
           (longlong)iVar2 + *(longlong *)(*(longlong *)(param_2 + 0x10) + 0x60);
      return;
    }
    FUN_141d50ba0(param_2,2,&UNK_144f3edc0);
  }
  return;
}


