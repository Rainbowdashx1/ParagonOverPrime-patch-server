// Entry: 14153f870
// Requested addresses: 14153f870
// Status: ok

undefined8 FUN_14153f870(longlong *param_1)

{
  undefined8 *puVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  longlong lVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong lVar8;
  undefined *puVar9;
  undefined *puVar10;
  longlong lVar11;
  longlong lVar12;
  undefined *puVar13;
  bool bVar14;
  undefined *puStack_38;
  int iStack_30;
  
  lVar5 = FUN_14153d080();
  if (lVar5 == 0) {
    return 0;
  }
  if (*(int *)(lVar5 + 0x3d0) - *(int *)(lVar5 + 0x3fc) < 1) {
    return 1;
  }
  FUN_141444f30(&puStack_38,1);
  uVar6 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar7 = FUN_1414a7550(uVar6);
  iVar4 = iStack_30;
  puVar10 = puStack_38;
  if ((lVar7 != 0) && (*(int *)(lVar5 + 0x3d0) != *(int *)(lVar5 + 0x3fc))) {
    puVar13 = &DAT_1444f7a80;
    lVar11 = 0;
    if (iStack_30 == 0) {
      puVar9 = &DAT_1444f7a80;
      iVar3 = 0;
    }
    else {
      iVar3 = iStack_30 + -1;
      puVar9 = puStack_38;
    }
    iVar3 = FUN_140805110(iVar3,puVar9);
    lVar8 = lVar5 + 0x400;
    if (*(longlong *)(lVar5 + 0x408) != 0) {
      lVar8 = *(longlong *)(lVar5 + 0x408);
    }
    iVar3 = *(int *)(lVar8 + ((longlong)*(int *)(lVar5 + 0x410) - 1U & (longlong)iVar3) * 4);
    if (iVar3 != -1) {
      lVar8 = *(longlong *)(lVar5 + 0x3c8);
      do {
        puVar1 = (undefined8 *)((longlong)iVar3 * 0x20 + lVar8);
        iVar2 = *(int *)(puVar1 + 1);
        if (iVar2 == iVar4) {
          if (1 < iVar2) {
            iVar4 = func_0x000141c73aa0(*puVar1,puVar10);
            bVar14 = iVar4 == 0;
            puVar10 = puStack_38;
            iVar4 = iStack_30;
            goto LAB_14153f994;
          }
LAB_14153f9b2:
          if (iVar3 != -1) {
            if (*(int *)(lVar5 + 0x3d0) == *(int *)(lVar5 + 0x3fc)) goto LAB_14153fa7d;
            if (iVar4 == 0) {
              iVar3 = 0;
            }
            else {
              iVar3 = iVar4 + -1;
              puVar13 = puVar10;
            }
            iVar3 = FUN_140805110(iVar3,puVar13);
            lVar8 = lVar5 + 0x400;
            if (*(longlong *)(lVar5 + 0x408) != 0) {
              lVar8 = *(longlong *)(lVar5 + 0x408);
            }
            iVar3 = *(int *)(lVar8 + ((longlong)*(int *)(lVar5 + 0x410) - 1U & (longlong)iVar3) * 4)
            ;
            if (iVar3 == -1) goto LAB_14153fa7d;
            lVar8 = *(longlong *)(lVar5 + 0x3c8);
            goto LAB_14153fa20;
          }
          break;
        }
        bVar14 = iVar2 + iVar4 == 1;
LAB_14153f994:
        if (bVar14) goto LAB_14153f9b2;
        lVar8 = *(longlong *)(lVar5 + 0x3c8);
        iVar3 = *(int *)((longlong)iVar3 * 0x20 + 0x18 + lVar8);
      } while (iVar3 != -1);
    }
  }
  goto LAB_14153faa3;
LAB_14153fa20:
  do {
    lVar12 = (longlong)iVar3 * 0x20;
    iVar2 = *(int *)((undefined8 *)(lVar8 + lVar12) + 1);
    if (iVar2 == iVar4) {
      if (1 < iVar2) {
        iVar4 = func_0x000141c73aa0(*(undefined8 *)(lVar8 + lVar12),puVar10);
        bVar14 = iVar4 == 0;
        puVar10 = puStack_38;
        iVar4 = iStack_30;
        goto LAB_14153fa54;
      }
LAB_14153fa6e:
      if (iVar3 != -1) {
        lVar11 = *(longlong *)(lVar5 + 0x3c8) + lVar12;
      }
      break;
    }
    bVar14 = iVar2 + iVar4 == 1;
LAB_14153fa54:
    if (bVar14) goto LAB_14153fa6e;
    lVar8 = *(longlong *)(lVar5 + 0x3c8);
    iVar3 = *(int *)(lVar8 + 0x18 + lVar12);
  } while (iVar3 != -1);
LAB_14153fa7d:
  if (*(int *)(lVar11 + 0x10) < (int)(uint)*(byte *)(lVar7 + 0x2250)) {
    if (puVar10 != (undefined *)0x0) {
      FUN_141ca4720(puVar10);
    }
    return 1;
  }
LAB_14153faa3:
  if (puVar10 != (undefined *)0x0) {
    FUN_141ca4720(puVar10);
  }
  return 0;
}


