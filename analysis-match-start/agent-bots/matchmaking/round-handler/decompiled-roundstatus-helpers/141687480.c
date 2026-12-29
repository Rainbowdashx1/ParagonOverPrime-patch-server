// Function: FUN_141687480
// Entry: 141687480
// Status: ok

void FUN_141687480(longlong param_1)

{
  longlong *plVar1;
  int iVar2;
  longlong lVar3;
  longlong *plVar4;
  longlong lVar5;
  uint uVar6;
  undefined8 uStackX_8;
  
  lVar3 = FUN_1433994e0(*(undefined8 *)(param_1 + 0xa0));
  if (lVar3 != 0) {
    plVar4 = *(longlong **)(lVar3 + 0x90);
    plVar1 = plVar4 + *(int *)(lVar3 + 0x98);
    for (; plVar4 != plVar1; plVar4 = plVar4 + 1) {
      lVar3 = *plVar4;
      FUN_141f88ac0(&uStackX_8,*(undefined8 *)(param_1 + 0xa0));
      if (*(int *)(lVar3 + 0x1378) != *(int *)(lVar3 + 0x13a4)) {
        uVar6 = (uint)((ulonglong)uStackX_8 >> 0x20);
        lVar5 = lVar3 + 0x13a8;
        if (*(longlong *)(lVar3 + 0x13b0) != 0) {
          lVar5 = *(longlong *)(lVar3 + 0x13b0);
        }
        iVar2 = *(int *)(lVar5 + ((longlong)(int)(uVar6 ^ (uint)uStackX_8) &
                                 (longlong)*(int *)(lVar3 + 0x13b8) - 1U) * 4);
        if (iVar2 != -1) {
          lVar3 = *(longlong *)(lVar3 + 0x1370);
          do {
            lVar5 = (longlong)iVar2 * 0x18;
            if (((uint)*(undefined8 *)(lVar5 + lVar3) == (uint)uStackX_8) &&
               ((uint)((ulonglong)*(undefined8 *)(lVar5 + lVar3) >> 0x20) == uVar6)) {
              if ((iVar2 != -1) && ((lVar5 + lVar3 != 0 && (*(longlong *)(lVar5 + lVar3 + 8) != 0)))
                 ) {
                FUN_14358db20();
              }
              break;
            }
            iVar2 = *(int *)(lVar5 + 0x10 + lVar3);
          } while (iVar2 != -1);
        }
      }
    }
  }
  return;
}


