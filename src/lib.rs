#[rustfmt::skip]
pub mod p521_scalar_32;
#[rustfmt::skip]
pub mod p521_scalar_32_orig;
#[rustfmt::skip]
pub mod p521_scalar_64;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convert_32_to_64() {
        const ONE64: [u64; 9] = [
            0xfb80000000000000,
            0x28a2482470b763cd,
            0x17e2251b23bb31dc,
            0xca4019ff5b847b2d,
            0x2d73cbc3e206834,
            0,
            0,
            0,
            0,
        ];

        const TWO64: [u64; 9] = [
            0xf700000000000000,
            0x51449048e16ec79b,
            0x2fc44a36477663b8,
            0x948033feb708f65a,
            0x5ae79787c40d069,
            0,
            0,
            0,
            0,
        ];

        for (i, monty64_expected) in [ONE64, TWO64].iter().enumerate() {
            let mut canonical32 = [0u32; 17];
            canonical32[0] = (i + 1) as u32;

            let mut monty32 =
                p521_scalar_32::fiat_p521_scalar_montgomery_domain_field_element([0u32; 17]);

            p521_scalar_32_orig::fiat_p521_scalar_to_montgomery(
                &mut monty32,
                &p521_scalar_32::fiat_p521_scalar_non_montgomery_domain_field_element(canonical32),
            );

            let monty64_actual = p521_scalar_32::scalar32_to_64(&monty32);
            assert_eq!(monty64_expected, &monty64_actual.0);
        }
    }

    // #[test]
    // fn one_is_multiplicative_identity_32() {
    //     use crate::p521_scalar_32_orig::{
    //         fiat_p521_scalar_montgomery_domain_field_element,
    //         fiat_p521_scalar_non_montgomery_domain_field_element,
    //     };
    //
    //     const ONE_NON_MONT: [u32; 17] = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    //
    //     let mut one = fiat_p521_scalar_montgomery_domain_field_element([0; 17]);
    //     p521_scalar_32_orig::fiat_p521_scalar_to_montgomery(
    //         &mut one,
    //         &fiat_p521_scalar_non_montgomery_domain_field_element(ONE_NON_MONT),
    //     );
    //
    //     let mut mul_ident = fiat_p521_scalar_montgomery_domain_field_element([0; 17]);
    //     p521_scalar_32_orig::fiat_p521_scalar_mul(&mut mul_ident, &one, &one);
    //
    //     assert_eq!(one.0, mul_ident.0);
    //
    //     let mut mul_ident2 = fiat_p521_scalar_montgomery_domain_field_element([0; 17]);
    //     p521_scalar_32::fiat_p521_scalar_mul(&mut mul_ident2, &one, &one);
    //
    //     assert_eq!(one.0, mul_ident2.0);
    // }

    #[test]
    fn one_is_multiplicative_identity_64() {
        use crate::p521_scalar_64::{
            fiat_p521_scalar_montgomery_domain_field_element,
            fiat_p521_scalar_non_montgomery_domain_field_element,
        };

        const ONE_NON_MONT: [u64; 9] = [2, 0, 0, 0, 0, 0, 0, 0, 0];

        let two_bytes = [
            2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let mut two = [0u64; 9];
        p521_scalar_64::fiat_p521_scalar_from_bytes(&mut two, &two_bytes);

        assert_eq!(two, ONE_NON_MONT);
    }
}
