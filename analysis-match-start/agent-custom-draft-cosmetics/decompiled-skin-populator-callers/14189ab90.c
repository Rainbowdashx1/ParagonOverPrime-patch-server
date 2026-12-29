// Function: FUN_14189ab90
// Entry: 14189ab90
// Status: ok

void FUN_14189ab90(undefined8 param_1,longlong *param_2)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  longlong *plVar3;
  char cVar4;
  longlong lVar5;
  undefined8 uVar6;
  longlong lVar7;
  undefined8 *puVar8;
  int iVar9;
  int iVar10;
  undefined8 *puVar11;
  longlong *plStackX_10;
  int aiStackX_18 [2];
  undefined8 *puStack_48;
  int iStack_40;
  int iStack_3c;
  
  puVar11 = (undefined8 *)0x0;
  puStack_48 = (undefined8 *)0x0;
  iVar9 = 0;
  iStack_40 = 0;
  iStack_3c = 0;
  iVar10 = 0;
  puVar8 = (undefined8 *)*param_2;
  puVar2 = puVar8 + (int)param_2[1];
  plStackX_10 = param_2;
  if (puVar8 != puVar2) {
    do {
      uVar6 = *puVar8;
      lVar5 = func_0x0001414a7540(param_1);
      FUN_14149bd10(lVar5 + 0xcf8,aiStackX_18,uVar6);
      if (aiStackX_18[0] != -1) {
        lVar7 = (longlong)aiStackX_18[0] * 0x400 + *(longlong *)(lVar5 + 0xcf8);
        lVar5 = lVar7 + 8;
        if (lVar7 == 0) {
          lVar5 = 0;
        }
        if (lVar5 != 0) {
          lVar7 = (longlong)iVar9;
          iStack_40 = iVar9 + 1;
          if (iVar10 < iStack_40) {
            FUN_141894540(&puStack_48,iVar9);
            puVar11 = puStack_48;
            iVar10 = iStack_3c;
          }
          iVar9 = iStack_40;
          FUN_141478a20(puVar11 + lVar7 * 0x7e,lVar5);
        }
      }
      puVar8 = puVar8 + 1;
    } while (puVar8 != puVar2);
  }
  plVar3 = plStackX_10;
  plStackX_10 = (longlong *)((ulonglong)plStackX_10 & 0xffffffffffffff00);
  FUN_141872820(puVar11,iVar9,0,&plStackX_10);
  *(undefined4 *)(plVar3 + 1) = 0;
  if (*(int *)((longlong)plVar3 + 0xc) != 0) {
    FUN_140864850(plVar3,0);
  }
  puVar2 = puVar11;
  if (puVar11 != puVar11 + (longlong)iVar9 * 0x7e) {
    puVar8 = puVar11 + 1;
    do {
      uVar6 = FUN_14153bcd0(param_1);
      cVar4 = FUN_14153fe20(uVar6,*puVar8);
      if (cVar4 == '\0') {
        iVar10 = (int)plVar3[1];
        *(int *)(plVar3 + 1) = iVar10 + 1;
        if (*(int *)((longlong)plVar3 + 0xc) < iVar10 + 1) {
          FUN_1408133f0(plVar3,iVar10);
        }
        *(undefined8 *)(*plVar3 + (longlong)iVar10 * 8) = *puVar8;
      }
      puVar1 = puVar8 + 0x7d;
      puVar8 = puVar8 + 0x7e;
    } while (puVar1 != puVar11 + (longlong)iVar9 * 0x7e);
  }
  for (; iVar9 != 0; iVar9 = iVar9 + -1) {
    FUN_141484cb0(puVar2);
    puVar2 = puVar2 + 0x7e;
  }
  if (puVar11 != (undefined8 *)0x0) {
    FUN_141ca4720(puVar11);
  }
  return;
}


