// Entry: 141f83e40
// Requested addresses: 141f83e40
// Status: ok

void FUN_141f83e40(undefined8 param_1,longlong param_2)

{
  byte bVar1;
  int iVar2;
  int *piVar3;
  char acStackX_10 [24];
  
  piVar3 = *(int **)(param_2 + 0x20);
  iVar2 = *piVar3;
  *(int **)(param_2 + 0x20) = piVar3 + 1;
  acStackX_10[0] = '\0';
  bVar1 = *(byte *)(piVar3 + 1);
  *(longlong *)(param_2 + 0x20) = (longlong)piVar3 + 5;
  (**(code **)((ulonglong)bVar1 * 8 + 0x146194490))
            (*(undefined8 *)(param_2 + 0x18),param_2,acStackX_10);
  if (acStackX_10[0] == '\0') {
    *(longlong *)(param_2 + 0x20) =
         (longlong)iVar2 + *(longlong *)(*(longlong *)(param_2 + 0x10) + 0x60);
  }
  return;
}


