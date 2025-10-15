use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("🦀 Welcome to Rust Guessing Game!");

    loop {
        let secret = rand::thread_rng().gen_range(1..=100);
        let mut tries = 0;

        println!("1부터 100 사이의 숫자를 맞춰보세요! (종료: q)");

        // 한 라운드
        loop {
            print!("입력 > ");
            // flush를 위해 stdout을 명시적으로 비움
            use std::io::Write;
            std::io::stdout().flush().ok();

            let mut guess = String::new();
            if io::stdin().read_line(&mut guess).is_err() {
                eprintln!("입력을 읽는 데 실패했습니다. 다시 시도하세요.");
                continue;
            }

            let guess = guess.trim();

            // 종료 처리
            if guess.eq_ignore_ascii_case("q") {
                println!("게임을 종료합니다. 안녕! 👋");
                return;
            }

            // 숫자 파싱
            let guess_num: u32 = match guess.parse() {
                Ok(n) if (1..=100).contains(&n) => n,
                Ok(_) => {
                    println!("⚠️ 1~100 사이의 정수를 입력하세요.");
                    continue;
                }
                Err(_) => {
                    println!("⚠️ 숫자를 입력하거나 q로 종료하세요.");
                    continue;
                }
            };

            tries += 1;

            match guess_num.cmp(&secret) {
                Ordering::Less => println!("🔼 더 큽니다!"),
                Ordering::Greater => println!("🔽 더 작습니다!"),
                Ordering::Equal => {
                    println!("🎉 정답! {} (시도 {}회)", secret, tries);
                    break;
                }
            }
        }

        // 다시 하기 여부
        loop {
            print!("다시 하시겠어요? (y/n) > ");
            use std::io::Write;
            std::io::stdout().flush().ok();

            let mut ans = String::new();
            if io::stdin().read_line(&mut ans).is_err() {
                println!("입력을 읽는 데 실패했습니다.");
                continue;
            }
            match ans.trim().to_lowercase().as_str() {
                "y" | "yes" => break,            // 새 라운드 시작
                "n" | "no"  => {
                    println!("플레이해줘서 고마워요! 👋");
                    return;
                }
                _ => println!("y 또는 n으로 입력해주세요."),
            }
        }
    }
}