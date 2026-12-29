// Entry: 1414ee5a0
// Requested addresses: 1414ee5a0
// Status: ok

ulonglong FUN_1414ee5a0(longlong param_1)

{
  int iVar1;
  ulonglong in_RAX;
  undefined8 uVar2;
  ulonglong uVar3;
  int iVar4;
  undefined8 *puVar5;
  undefined8 *puVar6;
  bool bVar7;
  longlong lStack_18;
  int iStack_10;
  
  if (*(longlong *)(param_1 + 0x28) != -1) {
    in_RAX = FUN_1414ee360();
    if (((char)in_RAX == '\0') && (*(longlong *)(param_1 + 0x28) != -1)) {
      uVar2 = func_0x00014153d070(param_1);
      in_RAX = FUN_141534060(uVar2,&lStack_18);
      puVar5 = *(undefined8 **)(param_1 + 0x48);
      puVar6 = puVar5 + (longlong)*(int *)(param_1 + 0x50) * 0x10;
      if (puVar5 != puVar6) {
        iVar4 = iStack_10;
        do {
          iVar1 = *(int *)(puVar5 + 1);
          if (iVar1 == iVar4) {
            if (iVar1 < 2) goto LAB_1414ee649;
            uVar3 = func_0x000141c73aa0(*puVar5,lStack_18);
            bVar7 = (int)uVar3 == 0;
            iVar4 = iStack_10;
          }
          else {
            uVar3 = (ulonglong)(uint)(iVar1 + iVar4);
            bVar7 = iVar1 + iVar4 == 1;
          }
          in_RAX = CONCAT71((int7)(uVar3 >> 8),bVar7);
          if (bVar7 != false) {
LAB_1414ee649:
            if (lStack_18 != 0) {
              FUN_141ca4720();
            }
            return (ulonglong)*(byte *)((longlong)puVar5 + 0x4d);
          }
          puVar5 = puVar5 + 0x10;
        } while (puVar5 != puVar6);
      }
      if (lStack_18 != 0) {
        in_RAX = FUN_141ca4720();
      }
    }
  }
  return in_RAX & 0xffffffffffffff00;
}


