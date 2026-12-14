import { useState, FormEvent } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router-dom';
import { useAuth } from '../hooks/useAuth';
import Card from '../components/Card';
import Input from '../components/Input';
import Button from '../components/Button';

export default function LoginPage() {
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const { login, isAuthenticated } = useAuth();

  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  const redirectTo = searchParams.get('redirect') || '/dashboard';

  if (isAuthenticated) {
    navigate(redirectTo, { replace: true });
    return null;
  }

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError(null);
    if (!email.trim() || !password) {
      setError('Email and password are required');
      return;
    }
    setLoading(true);
    const err = await login(email.trim(), password);
    setLoading(false);
    if (err) {
      setError(err);
    } else {
      navigate(redirectTo, { replace: true });
    }
  };

  return (
    <div className="max-w-md mx-auto px-4 py-12 sm:py-20">
      <Card padding="xl" border="gold" shadow="stage">
        <div className="text-center mb-8">
          <span className="text-4xl mb-2 block" aria-hidden="true">🦎</span>
          <h1 className="font-display text-2xl text-cream">Welcome back</h1>
          <p className="text-sm text-silver mt-1">Sign in to your goblin account</p>
        </div>

        <form onSubmit={handleSubmit} className="space-y-5">
          <Input
            label="Email"
            type="email"
            value={email}
            onChange={(e) => { setEmail(e.target.value); setError(null); }}
            placeholder="you@example.com"
            required
            autoComplete="email"
          />

          <Input
            label="Password"
            type="password"
            value={password}
            onChange={(e) => { setPassword(e.target.value); setError(null); }}
            placeholder="Your password"
            required
            autoComplete="current-password"
          />

          {error && (
            <div className="p-3 rounded-xl bg-ruby/10 border border-ruby/20 text-sm text-crimson">
              {error}
            </div>
          )}

          <Button
            variant="primary"
            type="submit"
            loading={loading}
            className="w-full"
          >
            Sign In
          </Button>
        </form>

        <p className="text-sm text-silver-dim text-center mt-6">
          Don't have an account?{' '}
          <Link to="/register" className="text-gold hover:text-gold-bright transition-colors">
            Create one
          </Link>
        </p>
      </Card>
    </div>
  );
}
