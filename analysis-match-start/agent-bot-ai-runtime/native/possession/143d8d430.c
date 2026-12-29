// Entry: 143d8d430
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143d8d430(longlong *param_1,longlong *param_2,float *param_3,char param_4)

{
  float fVar1;
  char cVar2;
  undefined8 uVar3;
  longlong lVar4;
  longlong lVar5;
  int iVar6;
  int iVar7;
  longlong *plVar8;
  int iVar9;
  longlong unaff_GS_OFFSET;
  float fVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  float fVar18;
  float fVar19;
  undefined1 auStack_198 [32];
  undefined1 *puStack_178;
  undefined8 uStack_170;
  undefined8 uStack_168;
  float fStack_160;
  undefined1 auStack_158 [4];
  float fStack_154;
  float afStack_150 [2];
  undefined1 auStack_148 [16];
  undefined1 auStack_138 [64];
  longlong lStack_f8;
  longlong lStack_d8;
  undefined8 uStack_c8;
  float fStack_c0;
  undefined8 uStack_bc;
  float fStack_b4;
  undefined8 uStack_b0;
  float fStack_a8;
  undefined8 uStack_a4;
  float fStack_9c;
  ulonglong uStack_98;
  
  uStack_98 = _DAT_146061e68 ^ (ulonglong)auStack_198;
  if ((param_2 == (longlong *)0x0) ||
     ((((*param_3 == 0.0 && (param_3[1] == 0.0)) && (param_3[2] == 0.0)) &&
      ((((**(code **)(*param_1 + 0x608))(param_1,param_3,&uStack_168), *param_3 == 0.0 &&
        (param_3[1] == 0.0)) && (param_3[2] == 0.0)))))) goto LAB_143d8d9ca;
  (**(code **)(*param_2 + 0x610))(param_2,auStack_148,param_1[0x4a]);
  if ((*(int *)(*(longlong *)(*(longlong *)(unaff_GS_OFFSET + 0x58) + (ulonglong)__tls_index * 8) +
               0xf8) < _DAT_1462f8438) && (FUN_1443f18d4(&DAT_1462f8438), _DAT_1462f8438 == -1)) {
    FUN_141d7df70(&DAT_1462f8430,&UNK_145394a10,1);
    FUN_1443f1874(&DAT_1462f8438);
  }
  puStack_178 = (undefined1 *)param_1[0x4a];
  FUN_143491c00(auStack_138,_DAT_1462f8430,auStack_158,1);
  FUN_143493c40(auStack_138,param_2);
  uVar3 = (**(code **)(*param_1 + 0x160))(param_1);
  uStack_170 = 0x1462a8150;
  puStack_178 = auStack_138;
  cVar2 = FUN_1434d37d0(uVar3,param_3,auStack_148,3);
  if (cVar2 != '\0') {
    lVar4 = FUN_143b9c230();
    iVar6 = 0;
    if ((*(int *)(param_2[2] + 0x38) < *(int *)(lVar4 + 0x38)) ||
       (*(longlong *)(*(longlong *)(param_2[2] + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) !=
        lVar4 + 0x30)) {
      lVar4 = param_2[0x26];
      plVar8 = (longlong *)0x0;
      if (lVar4 != 0) {
        lVar5 = FUN_143abb1d0();
        lVar4 = *(longlong *)(lVar4 + 0x10);
        if ((*(int *)(lVar5 + 0x38) <= *(int *)(lVar4 + 0x38)) &&
           (*(longlong *)(*(longlong *)(lVar4 + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8) ==
            lVar5 + 0x30)) goto LAB_143d8d602;
      }
    }
    else {
      plVar8 = param_2;
LAB_143d8d602:
      lVar4 = param_2[0x26];
      if (lVar4 == 0) {
        uStack_168 = _DAT_146106cf0;
        fStack_160 = _DAT_146106cf8;
      }
      else {
        uStack_168 = *(undefined8 *)(lVar4 + 0x1d0);
        fStack_160 = *(float *)(lVar4 + 0x1d8);
      }
      fVar1 = fStack_160;
      uVar3 = uStack_168;
      fVar15 = (float)uStack_168;
      fVar11 = uStack_168._4_4_;
      fVar10 = (fVar15 - *param_3) * (fVar15 - *param_3) +
               (uStack_168._4_4_ - param_3[1]) * (uStack_168._4_4_ - param_3[1]) +
               (fStack_160 - param_3[2]) * (fStack_160 - param_3[2]);
      if ((fVar10 <= 6.4e+07) && ((plVar8 != (longlong *)0x0 || (fVar10 <= 4e+06)))) {
        (**(code **)(*param_2 + 0x570))(param_2,afStack_150,&fStack_154);
        if ((param_4 == '\0') || ((*(byte *)(param_1 + 0x5a) & 4) == 0)) {
          fStack_160 = fVar1 + fStack_154;
          uStack_168 = uVar3;
          uVar3 = (**(code **)(*param_1 + 0x160))(param_1);
          uStack_170 = 0x1462a8150;
          puStack_178 = auStack_138;
          cVar2 = FUN_1434d37d0(uVar3,param_3,&uStack_168,3);
          if (cVar2 == '\0') goto LAB_143d8d985;
        }
        if (((*(uint *)(param_1 + 0x5a) & 8) == 0) &&
           (((param_4 == '\0' || ((*(uint *)(param_1 + 0x5a) & 4) != 0)) &&
            (fVar10 = param_3[1],
            0.0001 <= (afStack_150[0] * afStack_150[0]) /
                      ((fVar15 - *param_3) * (fVar15 - *param_3) +
                       (fVar11 - fVar10) * (fVar11 - fVar10) +
                      (fVar1 - param_3[2]) * (fVar1 - param_3[2])))))) {
          fVar18 = fVar15 - afStack_150[0];
          fVar15 = fVar15 + afStack_150[0];
          fStack_c0 = fVar1;
          iVar9 = 0;
          fStack_b4 = fVar1;
          fVar12 = fVar11 - afStack_150[0] * -1.0;
          fVar14 = fVar11 + afStack_150[0] * -1.0;
          fStack_a8 = fVar1;
          fStack_9c = fVar1;
          uStack_c8 = CONCAT44(fVar12,fVar18);
          iVar7 = 0;
          fVar12 = fVar12 - fVar10;
          uStack_bc = CONCAT44(fVar11 + afStack_150[0],fVar15);
          fVar13 = (fVar11 + afStack_150[0]) - fVar10;
          uStack_b0 = CONCAT44(fVar11 - afStack_150[0],fVar18);
          uStack_a4 = CONCAT44(fVar14,fVar15);
          fVar16 = (fVar15 - *param_3) * (fVar15 - *param_3);
          fVar19 = (fVar18 - *param_3) * (fVar18 - *param_3);
          fVar18 = (fVar1 - param_3[2]) * (fVar1 - param_3[2]);
          fVar17 = (fVar1 - param_3[2]) * (fVar1 - param_3[2]);
          fVar13 = fVar13 * fVar13 + fVar16 + fVar17;
          fVar12 = fVar12 * fVar12 + fVar19 + fVar18;
          fVar15 = fVar12;
          if (fVar13 <= fVar12) {
            if (fVar13 < fVar12) {
              iVar9 = 1;
              fVar15 = fVar13;
            }
          }
          else {
            iVar7 = 1;
            fVar12 = fVar13;
          }
          fVar11 = (fVar11 - afStack_150[0]) - fVar10;
          fVar18 = fVar11 * fVar11 + fVar19 + fVar18;
          if (fVar18 <= fVar12) {
            if (fVar18 < fVar15) {
              iVar9 = 2;
              fVar15 = fVar18;
            }
          }
          else {
            iVar7 = 2;
            fVar12 = fVar18;
          }
          fVar14 = fVar14 - fVar10;
          fVar17 = fVar14 * fVar14 + fVar16 + fVar17;
          fStack_160 = fVar1;
          if (fVar17 <= fVar12) {
            if (fVar17 < fVar15) {
              iVar9 = 3;
            }
          }
          else {
            iVar7 = 3;
          }
          do {
            if ((iVar6 != iVar9) && (iVar6 != iVar7)) {
              uVar3 = (**(code **)(*param_1 + 0x160))(param_1);
              uStack_170 = 0x1462a8150;
              puStack_178 = auStack_138;
              cVar2 = FUN_1434d37d0(uVar3,param_3,(longlong)&uStack_c8 + (longlong)iVar6 * 0xc,3);
              if (cVar2 == '\0') break;
            }
            iVar6 = iVar6 + 1;
          } while (iVar6 < 4);
        }
      }
    }
  }
LAB_143d8d985:
  if (lStack_d8 != 0) {
    FUN_141ca4720();
  }
  if (lStack_f8 != 0) {
    FUN_141ca4720();
  }
LAB_143d8d9ca:
  FUN_1443f1b00(uStack_98 ^ (ulonglong)auStack_198);
  return;
}


