// Requested: 1414e2240
// Entry: 1414e2240
// End: 1414e2493
// Status: ok

longlong * FUN_1414e2240(undefined8 param_1,longlong *param_2,char param_3,longlong *param_4)

{
  longlong *plVar1;
  longlong lVar2;
  uint uVar3;
  int iVar4;
  int iVar5;
  undefined8 uVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong *plVar9;
  int iVar10;
  int iVar11;
  longlong lVar12;
  longlong *plVar13;
  longlong lVar14;
  longlong *plStack_58;
  int iStack_50;
  int iStack_4c;
  longlong *plStack_48;
  int iStack_40;
  
  uVar6 = func_0x0001414a7540();
  FUN_1414a8090(uVar6);
  plVar9 = (longlong *)0x0;
  plStack_58 = (longlong *)0x0;
  iVar11 = 0;
  iVar10 = 0;
  iStack_4c = 0;
  plVar1 = plStack_48 + iStack_40;
  plVar13 = plStack_48;
  if (plStack_48 != plVar1) {
LAB_1414e22b0:
    lVar14 = *plVar13;
    plVar7 = (longlong *)*param_4;
    plVar8 = plVar7 + (int)param_4[1];
    if (plVar7 != plVar8) {
      do {
        if (*plVar7 == *(longlong *)(lVar14 + 8)) goto LAB_1414e237d;
        plVar7 = plVar7 + 1;
      } while (plVar7 != plVar8);
    }
    plVar8 = plVar9;
    if (param_3 == '\0') {
      if (plVar9 != plVar9 + iVar11) {
        do {
          if (*plVar8 == *(longlong *)(lVar14 + 8)) goto LAB_1414e2340;
          plVar8 = plVar8 + 1;
        } while (plVar8 != plVar9 + iVar11);
      }
      goto LAB_1414e234c;
    }
    if ((*(char *)(lVar14 + 0x10) == param_3) || (*(char *)(lVar14 + 0x11) == param_3)) {
      if (plVar9 != plVar9 + iVar11) {
        do {
          if (*plVar8 == *(longlong *)(lVar14 + 8)) goto LAB_1414e2340;
          plVar8 = plVar8 + 1;
        } while (plVar8 != plVar9 + iVar11);
      }
      goto LAB_1414e234c;
    }
    goto LAB_1414e237d;
  }
LAB_1414e2437:
  *param_2 = 0;
  if (plVar9 != (longlong *)0x0) {
    FUN_141ca4720(plVar9);
  }
  if (plStack_48 != (longlong *)0x0) {
    FUN_141ca4720(plStack_48);
  }
LAB_1414e245f:
  if (*param_4 != 0) {
    FUN_141ca4720();
  }
  return param_2;
LAB_1414e2340:
  if ((int)((longlong)plVar8 - (longlong)plVar9 >> 3) == -1) {
LAB_1414e234c:
    iStack_50 = iVar11 + 1;
    if (iVar10 < iStack_50) {
      FUN_1408133f0(&plStack_58,iVar11);
      plVar9 = plStack_58;
      iVar10 = iStack_4c;
    }
    plVar9[iVar11] = *(longlong *)(lVar14 + 8);
    iVar11 = iStack_50;
  }
LAB_1414e237d:
  plVar13 = plVar13 + 1;
  if (plVar13 == plVar1) goto code_r0x0001414e238a;
  goto LAB_1414e22b0;
code_r0x0001414e238a:
  if (iVar11 != 0) {
    if (1 < iVar11) {
      iVar11 = iVar11 + -1;
      iVar10 = 0;
      lVar14 = (longlong)iVar11;
      if (-1 < iVar11) {
        lVar12 = 0;
        do {
          if (iVar11 + 1 < 1) {
            iVar5 = 0;
          }
          else {
            uVar3 = rand();
            iVar4 = (int)((float)(uVar3 & 0x7fff) * (float)(iVar11 + 1) * 3.051851e-05);
            iVar5 = iVar11;
            if (iVar4 <= iVar11) {
              iVar5 = iVar4;
            }
          }
          iVar5 = iVar5 + iVar10;
          if (iVar10 != iVar5) {
            lVar2 = plVar9[lVar12];
            plVar9[lVar12] = plVar9[iVar5];
            plVar9[iVar5] = lVar2;
          }
          iVar10 = iVar10 + 1;
          iVar11 = iVar11 + -1;
          lVar12 = lVar12 + 1;
        } while (lVar12 <= lVar14);
      }
    }
    *param_2 = *plVar9;
    FUN_141ca4720(plVar9);
    if (plStack_48 != (longlong *)0x0) {
      FUN_141ca4720();
    }
    goto LAB_1414e245f;
  }
  goto LAB_1414e2437;
}

