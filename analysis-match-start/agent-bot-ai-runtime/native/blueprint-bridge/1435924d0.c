// Entry: 1435924d0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1435924d0(longlong *param_1,undefined1 (*param_2) [12])

{
  float fVar1;
  float fVar2;
  float fVar3;
  undefined1 auVar4 [16];
  undefined1 auVar5 [12];
  undefined1 auVar6 [12];
  int iVar7;
  undefined8 *puVar8;
  undefined1 auVar9 [16];
  float fVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  undefined1 auVar14 [16];
  undefined1 auVar15 [16];
  float fVar16;
  float fVar17;
  float fVar19;
  float fVar20;
  undefined1 auVar18 [16];
  undefined8 uStack_58;
  float fStack_50;
  undefined1 auStack_48 [64];
  
  fStack_50 = *(float *)(*param_2 + 8);
  uStack_58 = *(undefined8 *)*param_2;
  fVar16 = (float)uStack_58;
  iVar7 = _finite(SUB84((double)fVar16,0));
  if (iVar7 != 0) {
    fVar1 = uStack_58._4_4_;
    iVar7 = _finite(SUB84((double)uStack_58._4_4_,0));
    fVar2 = fStack_50;
    if ((((iVar7 != 0) && (iVar7 = _finite(SUB84((double)fStack_50,0)), iVar7 != 0)) &&
        (ABS(fVar16) < _DAT_145e411f0)) &&
       ((ABS(fVar1) < _DAT_145e411f0 && (ABS(fVar2) < _DAT_145e411f0)))) {
      fVar16 = (float)DAT_1462a9ed0;
      fVar1 = DAT_1462a9ed0._4_4_;
      fVar2 = DAT_1462a9ed0._8_4_;
      fVar3 = DAT_1462a9ed0._12_4_;
      auVar5 = *(undefined1 (*) [12])(param_1 + 0x51);
      auVar6 = *param_2;
      fVar17 = auVar5._0_4_ - auVar6._0_4_;
      fVar19 = auVar5._4_4_ - auVar6._4_4_;
      auVar14._4_4_ = fVar19;
      auVar14._0_4_ = fVar17;
      fVar20 = auVar5._8_4_ - auVar6._8_4_;
      auVar14._8_4_ = fVar20;
      auVar14._12_4_ = 0;
      auVar15 = divps(auVar14,_DAT_1462a9ed0);
      fVar10 = auVar15._0_4_;
      fVar11 = auVar15._4_4_;
      fVar12 = auVar15._8_4_;
      fVar13 = auVar15._12_4_;
      auVar9._0_4_ = 0.0 - (float)((uint)fVar16 & _DAT_1462a9ea0);
      auVar9._4_4_ = 0.0 - (float)((uint)fVar1 & uRam00000001462a9ea4);
      auVar9._8_4_ = 0.0 - (float)((uint)fVar2 & uRam00000001462a9ea8);
      auVar9._12_4_ = 0.0 - (float)((uint)fVar3 & uRam00000001462a9eac);
      auVar18._0_4_ =
           fVar17 - (float)(-(uint)(_DAT_1462a9ee0 <= (float)((uint)fVar10 & _DAT_1462a9ea0)) &
                            ((uint)(float)(int)fVar10 ^ (uint)fVar10) ^ (uint)(float)(int)fVar10) *
                    fVar16;
      auVar18._4_4_ =
           fVar19 - (float)(-(uint)(fRam00000001462a9ee4 <=
                                   (float)((uint)fVar11 & uRam00000001462a9ea4)) &
                            ((uint)(float)(int)fVar11 ^ (uint)fVar11) ^ (uint)(float)(int)fVar11) *
                    fVar1;
      auVar18._8_4_ =
           fVar20 - (float)(-(uint)(fRam00000001462a9ee8 <=
                                   (float)((uint)fVar12 & uRam00000001462a9ea8)) &
                            ((uint)(float)(int)fVar12 ^ (uint)fVar12) ^ (uint)(float)(int)fVar12) *
                    fVar2;
      auVar18._12_4_ =
           0.0 - (float)(-(uint)(fRam00000001462a9eec <=
                                (float)((uint)fVar13 & uRam00000001462a9eac)) &
                         ((uint)(float)(int)fVar13 ^ (uint)fVar13) ^ (uint)(float)(int)fVar13) *
                 fVar3;
      auVar4._4_4_ = (uint)fVar1 & uRam00000001462a9ea4;
      auVar4._0_4_ = (uint)fVar16 & _DAT_1462a9ea0;
      auVar4._8_4_ = (uint)fVar2 & uRam00000001462a9ea8;
      auVar4._12_4_ = (uint)fVar3 & uRam00000001462a9eac;
      auVar15 = minps(auVar18,auVar4);
      auVar15 = maxps(auVar9,auVar15);
      fVar10 = auVar15._0_4_;
      fVar11 = auVar15._4_4_;
      fVar12 = auVar15._8_4_;
      fVar13 = auVar15._12_4_;
      fVar10 = (float)(((uint)(fVar10 + fVar16) ^ (uint)fVar10) & -(uint)(0.0 <= fVar10) ^
                      (uint)(fVar10 + fVar16));
      fVar11 = (float)(((uint)(fVar11 + fVar1) ^ (uint)fVar11) & -(uint)(0.0 <= fVar11) ^
                      (uint)(fVar11 + fVar1));
      fVar12 = (float)(((uint)(fVar12 + fVar2) ^ (uint)fVar12) & -(uint)(0.0 <= fVar12) ^
                      (uint)(fVar12 + fVar2));
      fVar13 = (float)(((uint)(fVar13 + fVar3) ^ (uint)fVar13) & -(uint)(0.0 <= fVar13) ^
                      (uint)(fVar13 + fVar3));
      auVar15._4_4_ =
           -(uint)(0.001 < (float)((((uint)(fVar11 - fVar1) ^ (uint)fVar11) &
                                    -(uint)(fRam00000001462a9ec4 < fVar11) ^ (uint)fVar11) &
                                  uRam00000001462a9ea4));
      auVar15._0_4_ =
           -(uint)(0.001 < (float)((((uint)(fVar10 - fVar16) ^ (uint)fVar10) &
                                    -(uint)(_DAT_1462a9ec0 < fVar10) ^ (uint)fVar10) &
                                  _DAT_1462a9ea0));
      auVar15._8_4_ =
           -(uint)(0.001 < (float)((((uint)(fVar12 - fVar2) ^ (uint)fVar12) &
                                    -(uint)(fRam00000001462a9ec8 < fVar12) ^ (uint)fVar12) &
                                  uRam00000001462a9ea8));
      auVar15._12_4_ =
           -(uint)(0.001 < (float)((((uint)(fVar13 - fVar3) ^ (uint)fVar13) &
                                    -(uint)(fRam00000001462a9ecc < fVar13) ^ (uint)fVar13) &
                                  uRam00000001462a9eac));
      iVar7 = movmskps(iVar7,auVar15);
      if (iVar7 != 0) {
        param_1[0x51] = *(longlong *)*param_2;
        *(undefined4 *)(param_1 + 0x52) = *(undefined4 *)(*param_2 + 8);
        if ((param_1[0x26] != 0) && ((*(byte *)(param_1[0x26] + 0x14c) & 8) != 0)) {
          puVar8 = (undefined8 *)(**(code **)(*param_1 + 0x680))(param_1,auStack_48);
          uStack_58 = *puVar8;
          fStack_50 = *(float *)(puVar8 + 1);
          FUN_14353e1f0(param_1[0x26],&uStack_58,0,0,0);
        }
      }
    }
  }
  return;
}


