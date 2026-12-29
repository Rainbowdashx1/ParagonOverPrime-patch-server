// Entry: 141500b00
// Requested addresses: 141500b00
// Status: ok

void FUN_141500b00(longlong param_1,longlong *param_2,ulonglong param_3,longlong param_4)

{
  ushort *puVar1;
  int iVar2;
  ushort *puVar3;
  uint uVar4;
  bool bVar5;
  
  iVar2 = *(int *)(param_1 + 0x100);
  if (iVar2 == (int)param_2[1]) {
    if (iVar2 < 2) goto LAB_141500b74;
    puVar3 = *(ushort **)(param_1 + 0xf8);
    param_4 = *param_2 - (longlong)puVar3;
    do {
      puVar1 = (ushort *)((longlong)puVar3 + param_4);
      uVar4 = (uint)*puVar3 - (uint)*puVar1;
      param_3 = (ulonglong)uVar4;
      if (uVar4 != 0) break;
      puVar3 = puVar3 + 1;
    } while (*puVar1 != 0);
    bVar5 = uVar4 == 0;
  }
  else {
    bVar5 = iVar2 + (int)param_2[1] == 1;
  }
  if (!bVar5) {
    FUN_140804c60((undefined8 *)(param_1 + 0xf8),param_2,param_3,param_4,param_2);
    FUN_140be68a0(param_1 + 0x38,0);
  }
LAB_141500b74:
  if (*param_2 != 0) {
    FUN_141ca4720();
  }
  return;
}


